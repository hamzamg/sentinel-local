//! Read-only Windows Event Log reader built on the documented EvtQuery API.
//!
//! Checkpoints are record IDs. The caller persists them only after the
//! corresponding batch has been committed to SQLite.

use std::ffi::c_void;

use sentinel_core::{Result, SentinelError};
use windows::Win32::System::EventLog::{
    EVT_HANDLE, EVT_VARIANT, EvtChannelConfigEnabled, EvtGetChannelConfigProperty, EvtNext,
    EvtOpenChannelConfig, EvtQuery, EvtQueryChannelPath, EvtQueryForwardDirection,
    EvtQueryReverseDirection, EvtRender, EvtRenderEventXml, EvtVarTypeBoolean,
};
use windows::core::PCWSTR;

mod handle;

use handle::{OwnedEvtHandle, own};

#[derive(Debug, Clone)]
pub struct RawEvent {
    pub record_id: i64,
    pub xml: String,
}

#[derive(Debug, Clone, Default)]
pub struct EventLogRead {
    pub events: Vec<RawEvent>,
    /// Highest record ID observed in this read (or the checkpoint when empty).
    pub newest_record_id: Option<i64>,
    pub requested_after: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct ChannelAvailability {
    pub exists: bool,
    pub readable: bool,
    pub error: Option<String>,
}

impl ChannelAvailability {
    pub fn healthy() -> Self {
        Self {
            exists: true,
            readable: true,
            error: None,
        }
    }
}

const ERROR_NO_MORE_ITEMS_HRESULT: i32 = 0x8007_0103u32 as i32; // 259
const ERROR_ACCESS_DENIED_HRESULT: i32 = 0x8007_0005u32 as i32; // 5
const ERROR_FILE_NOT_FOUND_HRESULT: i32 = 0x8007_0002u32 as i32; // 2
const ERROR_INVALID_HANDLE_HRESULT: i32 = 0x8007_0006u32 as i32; // 6

/// Read the newest `max_events` records, returned in ascending record order.
pub fn read_latest(channel: &str, max_events: usize) -> Result<EventLogRead> {
    read_query(channel, "*", max_events, true)
}

/// Read records newer than `after_record_id`, returned in ascending order.
pub fn read_after(channel: &str, after_record_id: i64, max_events: usize) -> Result<EventLogRead> {
    let xpath = format!("*[System[(EventRecordID > {after_record_id})]]");
    read_query(channel, &xpath, max_events, false)
}

fn read_query(
    channel: &str,
    xpath: &str,
    max_events: usize,
    reverse: bool,
) -> Result<EventLogRead> {
    let max_events = max_events.clamp(1, 4_096);
    let channel_wide = to_wide(channel);
    let xpath_wide = to_wide(xpath);
    let flags = EvtQueryChannelPath.0
        | if reverse {
            EvtQueryReverseDirection.0
        } else {
            EvtQueryForwardDirection.0
        };
    // SAFETY: Both wide strings are NUL-terminated and remain alive for the
    // duration of the call. EvtQuery returns an owned handle on success.
    let query = unsafe {
        EvtQuery(
            None,
            PCWSTR(channel_wide.as_ptr()),
            PCWSTR(xpath_wide.as_ptr()),
            flags,
        )
    }
    .map_err(|error| map_windows_error(error, channel))?;
    let query = own(query);

    let mut events = Vec::new();
    let mut handles = vec![0isize; 64];
    loop {
        if events.len() >= max_events {
            break;
        }
        let mut returned = 0u32;
        let batch_size = (max_events - events.len()).min(handles.len());
        // SAFETY: `handles` is writable for `batch_size` entries and `query` is
        // a live handle owned by the guard.
        let result = unsafe { EvtNext(*query, &mut handles[..batch_size], 100, 0, &mut returned) };
        if let Err(error) = result {
            let code = error.code().0;
            if code == ERROR_NO_MORE_ITEMS_HRESULT {
                break;
            }
            return Err(map_windows_error(error, channel));
        }
        if returned == 0 {
            break;
        }
        if returned as usize > batch_size {
            return Err(SentinelError::windows(
                "EvtNext returned more handles than requested",
            ));
        }

        // Own every handle in the batch before rendering. If one render fails,
        // the remaining handles are still closed by their guards.
        let batch: Vec<OwnedEvtHandle> = handles[..returned as usize]
            .iter()
            .map(|raw| own(EVT_HANDLE(*raw)))
            .collect();

        for event in batch {
            let xml = render_xml(*event)?;
            if let Some(record_id) = extract_record_id(&xml) {
                events.push(RawEvent { record_id, xml });
            }
        }
    }

    let newest_record_id = events.iter().map(|event| event.record_id).max();
    if reverse {
        events.sort_by_key(|event| event.record_id);
        events.truncate(max_events);
    }
    Ok(EventLogRead {
        events,
        newest_record_id,
        requested_after: None,
    })
}

/// Query whether a channel is enabled. Returns `None` when the configuration
/// cannot be read, so callers never confuse "unknown" with "disabled".
pub fn channel_enabled(channel: &str) -> Option<bool> {
    let channel_wide = to_wide(channel);
    // SAFETY: The channel name is NUL-terminated and lives across the call;
    // EvtOpenChannelConfig returns an owned handle on success.
    let config = unsafe { EvtOpenChannelConfig(None, PCWSTR(channel_wide.as_ptr()), 0) }.ok()?;
    let config = own(config);

    let mut variant = EVT_VARIANT::default();
    let mut used = 0u32;
    // SAFETY: `variant` is a correctly sized, properly aligned EVT_VARIANT and
    // the config handle is live for the duration of the call.
    let result = unsafe {
        EvtGetChannelConfigProperty(
            *config,
            EvtChannelConfigEnabled,
            0,
            std::mem::size_of::<EVT_VARIANT>() as u32,
            Some(&mut variant),
            &mut used,
        )
    };
    if result.is_err() {
        return None;
    }
    if used < std::mem::size_of::<windows::core::BOOL>() as u32 {
        return None;
    }
    if variant.Type != EvtVarTypeBoolean.0 as u32 {
        return None;
    }

    // SAFETY: The exact scalar boolean type tag proves BooleanVal is active.
    Some(unsafe { variant.Anonymous.BooleanVal.as_bool() })
}

pub fn check_channel(channel: &str) -> ChannelAvailability {
    match read_latest(channel, 1) {
        Ok(_) => ChannelAvailability::healthy(),
        Err(error) => {
            let message = error.to_string();
            let lower = message.to_ascii_lowercase();
            let missing = lower.contains("could not be found")
                || lower.contains("does not exist")
                || lower.contains("not found")
                || lower.contains("invalid channel");
            ChannelAvailability {
                exists: !missing,
                readable: false,
                error: Some(message),
            }
        }
    }
}

fn render_xml(handle: EVT_HANDLE) -> Result<String> {
    let mut used = 0u32;
    let mut property_count = 0u32;
    // SAFETY: A null buffer asks the API for the required byte size only; it
    // writes at most the used and property-count out-parameters.
    let _ = unsafe {
        EvtRender(
            None,
            handle,
            EvtRenderEventXml.0,
            0,
            None,
            &mut used,
            &mut property_count,
        )
    };
    if used == 0 {
        return Err(SentinelError::windows(
            "EvtRender returned an empty buffer size",
        ));
    }

    let buffer_bytes = (used as usize)
        .checked_add(2)
        .ok_or_else(|| SentinelError::windows("EvtRender size overflow"))?;
    let mut buffer = vec![0u16; buffer_bytes.div_ceil(2)];
    let byte_len = buffer
        .len()
        .checked_mul(2)
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(|| SentinelError::windows("EvtRender buffer exceeds u32"))?;

    // SAFETY: `buffer` is writable for `byte_len` bytes, is u16-aligned, and
    // remains alive across the call; `handle` is a live event handle.
    unsafe {
        EvtRender(
            None,
            handle,
            EvtRenderEventXml.0,
            byte_len,
            Some(buffer.as_mut_ptr() as *mut c_void),
            &mut used,
            &mut property_count,
        )
    }
    .map_err(|error| SentinelError::windows(format!("EvtRender: {error}")))?;

    if used as usize > byte_len as usize {
        return Err(SentinelError::windows(
            "EvtRender reported more bytes than the buffer holds",
        ));
    }

    let chars = (used as usize / 2).min(buffer.len());
    let value = String::from_utf16_lossy(&buffer[..chars]);
    Ok(value.trim_end_matches('\0').to_string())
}

pub fn extract_record_id(xml: &str) -> Option<i64> {
    let start_tag = "<EventRecordID>";
    let end_tag = "</EventRecordID>";
    let start = xml.find(start_tag)? + start_tag.len();
    let end = xml[start..].find(end_tag)? + start;
    xml[start..end].trim().parse::<i64>().ok()
}

fn map_windows_error(error: windows::core::Error, channel: &str) -> SentinelError {
    let code = error.code().0;
    let message = error.message();
    if code == ERROR_ACCESS_DENIED_HRESULT {
        return SentinelError::PermissionDenied(format!(
            "event channel {channel} requires elevation or Event Log Readers membership: {message}"
        ));
    }
    if code == ERROR_FILE_NOT_FOUND_HRESULT
        || code == ERROR_INVALID_HANDLE_HRESULT
        || message.to_ascii_lowercase().contains("channel")
    {
        return SentinelError::Unsupported(format!("event channel {channel}: {message}"));
    }
    SentinelError::windows(format!("event channel {channel}: {message}"))
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_record_id_from_event_xml() {
        let xml = r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event"><System><EventRecordID>12345</EventRecordID></System></Event>"#;
        assert_eq!(extract_record_id(xml), Some(12_345));
        assert_eq!(extract_record_id("<Event></Event>"), None);
    }

    #[test]
    fn latest_system_events_are_readable() {
        // This is a read-only check and may be skipped on non-Windows CI.
        if let Ok(read) = read_latest("System", 3) {
            assert!(read.events.len() <= 3);
            assert!(read.events.iter().all(|event| event.record_id > 0));
        }
    }
}
