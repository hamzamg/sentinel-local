use std::mem::size_of;
use std::sync::OnceLock;

use chrono::{DateTime, TimeZone, Utc};
use sentinel_core::model::{ProcessInfo, SignatureInfo};
use sentinel_core::paths::classify_path;
use sentinel_core::time::now_utc;
use sentinel_core::util::process_identity;
use sentinel_core::{Result, SentinelError};
use windows::Win32::Foundation::{FILETIME, HANDLE};
use windows::Win32::Security::{
    GetTokenInformation, LookupAccountSidW, SID_NAME_USE, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::SystemInformation::GetTickCount64;
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{Owned, PWSTR};

use crate::win32;

static BOOT_ID: OnceLock<String> = OnceLock::new();

pub fn boot_id() -> String {
    BOOT_ID
        .get_or_init(|| {
            // SAFETY: GetTickCount64 has no pointer or lifetime preconditions.
            let uptime_seconds = unsafe { GetTickCount64() } / 1000;
            let boot = Utc::now() - chrono::Duration::seconds(uptime_seconds as i64);
            sentinel_core::util::stable_key(&["boot", &boot.timestamp().to_string()])
        })
        .clone()
}

/// Enumerate current processes with best-effort path, user and creation time.
/// Access-denied fields are left empty rather than failing the whole snapshot.
pub fn collect_processes() -> Result<Vec<ProcessInfo>> {
    let now = now_utc();
    let boot = boot_id();
    // SAFETY: CreateToolhelp32Snapshot returns an owned handle; wrapping it in
    // Owned transfers that ownership to the guard.
    let snapshot = unsafe {
        Owned::new(
            CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map_err(|error| {
                SentinelError::windows(format!("CreateToolhelp32Snapshot: {error}"))
            })?,
        )
    };

    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut result = Vec::new();
    // SAFETY: `entry` is initialized with the required dwSize and lives for the
    // duration of the call; the snapshot handle is valid.
    let mut ok = unsafe { Process32FirstW(*snapshot, &mut entry) }.is_ok();
    while ok {
        let pid = entry.th32ProcessID;
        let name = wide_array_to_string(&entry.szExeFile);
        if pid != 0 {
            let (image_path, creation_time, user, session_id) = process_details(pid);
            let identity = process_identity(&boot, pid, creation_time);
            let path_scope = image_path
                .as_deref()
                .map(classify_path)
                .unwrap_or(sentinel_core::paths::PathScope::Other);
            result.push(ProcessInfo {
                identity,
                pid,
                parent_pid: Some(entry.th32ParentProcessID),
                name,
                image_path,
                user,
                session_id,
                creation_time,
                command_line: None,
                signature: SignatureInfo::default(),
                sha256: None,
                first_seen: now,
                last_seen: now,
                path_scope,
                is_new: false,
            });
        }
        // SAFETY: `entry` was initialized by Process32FirstW and the snapshot
        // handle is valid for the duration of the enumeration.
        ok = unsafe { Process32NextW(*snapshot, &mut entry) }.is_ok();
    }
    result.sort_by_key(|process| process.pid);
    Ok(result)
}

fn process_details(
    pid: u32,
) -> (
    Option<String>,
    Option<DateTime<Utc>>,
    Option<String>,
    Option<u32>,
) {
    let mut image_path = None;
    let mut creation_time = None;
    let mut user = None;
    let mut session_id = None;

    // SAFETY: OpenProcess returns an owned handle on success.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) };
    if let Ok(handle) = process {
        // SAFETY: `handle` is an owned process handle returned by OpenProcess.
        let handle = unsafe { Owned::new(handle) };

        let mut buffer = vec![0u16; 32_768];
        let mut size = buffer.len() as u32;
        // SAFETY: `buffer` is writable for `size` UTF-16 code units and remains
        // alive across the call; `handle` has query access.
        if unsafe {
            QueryFullProcessImageNameW(
                *handle,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut size,
            )
        }
        .is_ok()
        {
            let written = (size as usize).min(buffer.len());
            image_path = Some(String::from_utf16_lossy(&buffer[..written]));
        }

        let mut creation = FILETIME::default();
        let mut exit = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user_time = FILETIME::default();
        // SAFETY: `handle` has query access and the four FILETIME out-pointers
        // are valid for writes.
        if unsafe {
            GetProcessTimes(
                *handle,
                &mut creation,
                &mut exit,
                &mut kernel,
                &mut user_time,
            )
        }
        .is_ok()
        {
            creation_time = filetime_to_datetime(&creation);
        }

        user = token_user(*handle).ok();

        let mut session = 0u32;
        // SAFETY: `session` is a valid u32 out-pointer for the call.
        if unsafe { ProcessIdToSessionId(pid, &mut session) }.is_ok() {
            session_id = Some(session);
        }
    }

    (image_path, creation_time, user, session_id)
}

fn token_user(process: HANDLE) -> Result<String> {
    let mut token = HANDLE::default();
    // SAFETY: `process` is a valid process handle with query access; `token`
    // receives an owned token handle on success.
    unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) }
        .map_err(|error| SentinelError::permission(error.to_string()))?;

    // SAFETY: OpenProcessToken returned an owned handle on success.
    let token = unsafe { Owned::new(token) };

    let mut needed = 0u32;
    // SAFETY: A null buffer asks the API for the required size only; it writes
    // at most the size out-parameter.
    let _ = unsafe { GetTokenInformation(*token, TokenUser, None, 0, &mut needed) };
    if needed == 0 {
        return Err(SentinelError::permission("token user size unavailable"));
    }

    let mut storage = win32::usize_storage(needed)
        .ok_or_else(|| SentinelError::permission("token user buffer too large"))?;
    let capacity = std::mem::size_of_val(storage.as_slice());
    let mut used = u32::try_from(capacity)
        .map_err(|_| SentinelError::permission("token user buffer too large"))?;
    // SAFETY: `storage` is usize-aligned, `used` is its exact byte capacity,
    // and the API writes into that capacity.
    unsafe {
        GetTokenInformation(
            *token,
            TokenUser,
            Some(storage.as_mut_ptr().cast()),
            used,
            &mut used,
        )
    }
    .map_err(|error| SentinelError::permission(error.to_string()))?;

    if (used as usize) < std::mem::size_of::<TOKEN_USER>() || used as usize > capacity {
        return Err(SentinelError::permission("invalid token user size"));
    }

    // SAFETY: `storage` is usize-aligned and `used` proves it contains at least
    // one complete TOKEN_USER; the SID pointer points into the same allocation.
    let token_user = unsafe { &*(storage.as_ptr().cast::<TOKEN_USER>()) };
    let sid = token_user.User.Sid;

    let mut name_len = 0u32;
    let mut domain_len = 0u32;
    let mut use_type = SID_NAME_USE::default();
    // SAFETY: Null output buffers ask the API for the required lengths only;
    // it writes at most the two length out-parameters and the SID type.
    let _ = unsafe {
        LookupAccountSidW(
            windows::core::PCWSTR::null(),
            sid,
            None,
            &mut name_len,
            None,
            &mut domain_len,
            &mut use_type,
        )
    };
    if name_len == 0 {
        return Err(SentinelError::permission("account name unavailable"));
    }

    let mut name = vec![0u16; name_len as usize];
    let mut domain = vec![0u16; domain_len as usize];
    let domain_ptr = if domain.is_empty() {
        None
    } else {
        Some(PWSTR(domain.as_mut_ptr()))
    };
    // SAFETY: Both buffers are writable for their declared lengths, the SID is
    // valid for the lifetime of `storage`, and the output pointers are valid.
    unsafe {
        LookupAccountSidW(
            windows::core::PCWSTR::null(),
            sid,
            Some(PWSTR(name.as_mut_ptr())),
            &mut name_len,
            domain_ptr,
            &mut domain_len,
            &mut use_type,
        )
    }
    .map_err(|error| SentinelError::permission(error.to_string()))?;

    if name_len as usize > name.len() || domain_len as usize > domain.len() {
        return Err(SentinelError::permission("account name exceeds buffer"));
    }

    let name = String::from_utf16_lossy(&name[..name_len as usize]);
    let domain = String::from_utf16_lossy(&domain[..domain_len as usize]);
    Ok(if domain.is_empty() {
        name
    } else {
        format!("{domain}\\{name}")
    })
}

fn filetime_to_datetime(time: &FILETIME) -> Option<DateTime<Utc>> {
    let ticks = ((time.dwHighDateTime as u64) << 32) | time.dwLowDateTime as u64;
    if ticks == 0 {
        return None;
    }
    // FILETIME is 100 ns intervals since 1601-01-01.
    let unix_100ns = ticks.checked_sub(116_444_736_000_000_000)?;
    let seconds = (unix_100ns / 10_000_000) as i64;
    let nanos = ((unix_100ns % 10_000_000) * 100) as u32;
    Utc.timestamp_opt(seconds, nanos).single()
}

fn wide_array_to_string(value: &[u16]) -> String {
    let end = value
        .iter()
        .position(|item| *item == 0)
        .unwrap_or(value.len());
    String::from_utf16_lossy(&value[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_id_is_stable() {
        assert_eq!(boot_id(), boot_id());
    }

    #[test]
    fn filetime_zero_is_none() {
        assert!(filetime_to_datetime(&FILETIME::default()).is_none());
    }
}
