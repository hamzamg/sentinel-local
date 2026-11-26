#![forbid(unsafe_code)]

//! Normalize native Windows Event Log XML and Sysmon XML into one event shape.
//!
//! Field values are truncated and redacted before they reach storage. Raw
//! command lines are never returned from this crate.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sentinel_core::Result;
use sentinel_core::model::{EventRecord, Fact, SignatureStatus};
use sentinel_core::paths::classify_path;
use sentinel_core::redact::redact_text;
use sentinel_core::time::now_utc;
use sentinel_core::util::{entity_key_for_image, stable_key, truncate_chars};
use sentinel_sysmon::{SysmonEvent, is_sysmon_channel, parse_sysmon};

mod classify;
mod fields;

/// Parse one rendered event XML. Returns `None` for malformed or unrecognized
/// shapes; the caller must count those as normalization errors rather than
/// dropping them silently.
pub fn normalize_xml(xml: &str, channel_hint: &str) -> Result<Option<EventRecord>> {
    if (is_sysmon_channel(channel_hint) || xml.contains("Microsoft-Windows-Sysmon"))
        && let Some(event) = parse_sysmon(xml)?
    {
        return Ok(Some(normalize_sysmon(&event)));
    }
    let document = roxmltree::Document::parse(xml).map_err(|error| {
        sentinel_core::SentinelError::Validation(format!("event XML parse: {error}"))
    })?;
    let root = document.root_element();
    let Some(system) = root
        .descendants()
        .find(|node| node.is_element() && node.has_tag_name("System"))
    else {
        return Ok(None);
    };
    let event_id: u32 = child_text(system, "EventID")
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0);
    if event_id == 0 {
        return Ok(None);
    }
    let channel = child_text(system, "Channel").unwrap_or_else(|| channel_hint.to_string());
    let provider = system
        .children()
        .find(|node| node.has_tag_name("Provider"))
        .and_then(|node| node.attribute("Name"))
        .unwrap_or("")
        .to_string();
    let computer = child_text(system, "Computer").unwrap_or_default();
    let _ = computer;
    let record_id =
        child_text(system, "EventRecordID").and_then(|value| value.trim().parse::<i64>().ok());
    let timestamp = system
        .children()
        .find(|node| node.has_tag_name("TimeCreated"))
        .and_then(|node| node.attribute("SystemTime"))
        .and_then(parse_time)
        .unwrap_or_else(now_utc);
    let level = normalize_level(child_text(system, "Level").as_deref());

    let mut fields = BTreeMap::new();
    if let Some(event_data) = root
        .descendants()
        .find(|node| node.is_element() && node.has_tag_name("EventData"))
    {
        for data in event_data
            .children()
            .filter(|node| node.has_tag_name("Data"))
        {
            let name = data
                .attribute("Name")
                .map(str::to_string)
                .unwrap_or_else(|| format!("data_{}", fields.len()));
            let value = data.text().unwrap_or("").trim();
            if value.is_empty() {
                continue;
            }
            let value = redact_text(value);
            fields.insert(name, truncate_chars(&value, 1_024));
        }
    }
    // Some providers use UserData instead of EventData.
    if fields.is_empty()
        && let Some(user_data) = root
            .descendants()
            .find(|node| node.has_tag_name("UserData"))
    {
        for node in user_data.descendants().filter(|node| node.is_element()) {
            if let Some(text) = node.text() {
                let value = redact_text(text.trim());
                if !value.is_empty() {
                    fields.insert(
                        node.tag_name().name().to_string(),
                        truncate_chars(&value, 1_024),
                    );
                }
            }
        }
    }

    let (kind, summary) = classify_native(&channel, &provider, event_id, &fields);
    let image = field(
        &fields,
        &[
            "Image",
            "NewProcessName",
            "ProcessName",
            "ImageFileName",
            "ServiceFileName",
            "TargetImage",
        ],
    );
    let process_id =
        field(&fields, &["ProcessId", "NewProcessId"]).and_then(|value| parse_pid(&value));
    let user = field(
        &fields,
        &["TargetUserName", "SubjectUserName", "AccountName", "User"],
    );
    let account = field(
        &fields,
        &["TargetUserName", "SubjectUserName", "AccountName"],
    );
    let remote_address = field(&fields, &["IpAddress", "RemoteAddress", "DestinationIp"])
        .filter(|value| value != "-" && value != "::1" && value != "127.0.0.1");
    let remote_port = field(&fields, &["IpPort", "RemotePort", "DestinationPort"])
        .and_then(|value| value.parse::<u16>().ok());
    let entity = image
        .as_deref()
        .map(|value| entity_key_for_image(Some(value), ""))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            let id = record_id
                .map(|value| value.to_string())
                .unwrap_or_else(|| stable_key(&[xml]));
            format!("event:{}:{}", channel, id)
        });
    let event_key = record_id
        .map(|value| format!("event:{}:{}", channel, value))
        .unwrap_or_else(|| stable_key(&["event", &channel, xml]));

    Ok(Some(EventRecord {
        event_key,
        timestamp,
        channel: channel.clone(),
        provider,
        event_id,
        level,
        kind,
        summary,
        source: if channel.starts_with("Security") {
            "security-log".to_string()
        } else {
            "eventlog".to_string()
        },
        entity_key: Some(entity),
        process_id,
        process_guid: None,
        image_path: image,
        user,
        remote_address,
        remote_port,
        account,
        fields,
        confidence_note: Some(if channel == "Security" {
            "Native Security event".to_string()
        } else {
            "Native event log record".to_string()
        }),
    }))
}

fn normalize_sysmon(event: &SysmonEvent) -> EventRecord {
    let entity = event
        .image
        .as_deref()
        .map(|value| entity_key_for_image(Some(value), ""))
        .filter(|value| !value.is_empty())
        .or_else(|| {
            event
                .target
                .as_deref()
                .map(|value| entity_key_for_image(Some(value), ""))
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_else(|| format!("sysmon:{}", event.record_id.unwrap_or_default()));
    let mut fields = BTreeMap::new();
    for (key, value) in &event.fields {
        fields.insert(key.clone(), truncate_chars(&redact_text(value), 1_024));
    }
    if let Some(command) = &event.command_line {
        fields.insert("CommandLine".into(), truncate_chars(command, 1_024));
    }
    EventRecord {
        event_key: event
            .record_id
            .map(|value| format!("sysmon:{}", value))
            .unwrap_or_else(|| {
                stable_key(&["sysmon", &event.summary, &event.timestamp.to_rfc3339()])
            }),
        timestamp: event.timestamp,
        channel: sentinel_sysmon::SYSMON_CHANNEL.to_string(),
        provider: sentinel_sysmon::SYSMON_PROVIDER.to_string(),
        event_id: event.event_id,
        level: "information".to_string(),
        kind: event.kind.clone(),
        summary: event.summary.clone(),
        source: "sysmon".to_string(),
        entity_key: Some(entity),
        process_id: event.process_id,
        process_guid: event.process_guid.clone(),
        image_path: event.image.clone(),
        user: event.user.clone(),
        remote_address: event.remote_ip.clone(),
        remote_port: event.remote_port,
        account: None,
        fields,
        confidence_note: Some("Sysmon event (pre-existing channel)".to_string()),
    }
}

/// Convert an event to a rule-engine fact without losing its event identity.
pub fn event_to_fact(event: &EventRecord) -> Fact {
    let display_name = event
        .fields
        .get("ServiceName")
        .cloned()
        .or_else(|| {
            event
                .image_path
                .as_deref()
                .and_then(|path| path.rsplit(['\\', '/']).next())
                .map(str::to_string)
        })
        .or_else(|| event.account.clone())
        .unwrap_or_else(|| event.summary.clone());
    let mut fact = Fact::new(
        &event.kind,
        event
            .entity_key
            .clone()
            .unwrap_or_else(|| event.event_key.clone()),
        display_name,
    );
    fact.timestamp = event.timestamp;
    fact.process_id = event.process_id;
    fact.process_guid = event.process_guid.clone();
    fact.image_path = event.image_path.clone();
    fact.signature_status = SignatureStatus::Unknown;
    fact.user = event.user.clone();
    fact.path_scope = event
        .image_path
        .as_deref()
        .map(classify_path)
        .unwrap_or(sentinel_core::paths::PathScope::Other);
    fact.remote_address = event.remote_address.clone();
    fact.remote_port = event.remote_port;
    fact.account = event.account.clone();
    fact.details = event.fields.clone();
    fact.details
        .insert("event_key".into(), event.event_key.clone());
    fact.details
        .insert("event_id".into(), event.event_id.to_string());
    fact.source = event.source.clone();
    fact.confidence_note = event.confidence_note.clone();
    fact
}

use classify::classify_native;
use fields::field;

fn normalize_level(level: Option<&str>) -> String {
    match level.map(str::trim) {
        Some("1") => "critical".to_string(),
        Some("2") => "error".to_string(),
        Some("3") => "warning".to_string(),
        Some("4") => "information".to_string(),
        Some("5") => "verbose".to_string(),
        _ => "information".to_string(),
    }
}

fn parse_pid(value: &str) -> Option<u32> {
    let value = value.trim();
    if let Some(hex) = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16).ok()
    } else {
        value.parse().ok()
    }
}

fn child_text(node: roxmltree::Node<'_, '_>, name: &str) -> Option<String> {
    node.children()
        .find(|child| child.is_element() && child.has_tag_name(name))
        .and_then(|child| child.text())
        .map(|value| value.trim().to_string())
}

fn parse_time(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|value| value.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAILED_LOGON: &str = r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">
      <System>
        <Provider Name="Microsoft-Windows-Security-Auditing"/>
        <EventID>4625</EventID>
        <Channel>Security</Channel>
        <Computer>test-host</Computer>
        <EventRecordID>777</EventRecordID>
        <Level>0</Level>
        <TimeCreated SystemTime="2026-11-24T10:00:00.000Z"/>
      </System>
      <EventData>
        <Data Name="TargetUserName">alice</Data>
        <Data Name="IpAddress">203.0.113.5</Data>
        <Data Name="IpPort">50000</Data>
        <Data Name="CommandLine">runas /user:alice password=hunter2</Data>
      </EventData>
    </Event>"#;

    #[test]
    fn normalizes_failed_logon_and_redacts_fields() {
        let event = normalize_xml(FAILED_LOGON, "Security")
            .expect("parse")
            .expect("event");
        assert_eq!(event.kind, "logon_failed");
        assert_eq!(event.account.as_deref(), Some("alice"));
        assert_eq!(event.remote_address.as_deref(), Some("203.0.113.5"));
        assert!(!event.fields["CommandLine"].contains("hunter2"));
    }

    #[test]
    fn normalizes_service_installation() {
        let xml = r#"<Event><System><Provider Name="Service Control Manager"/><EventID>7045</EventID><Channel>System</Channel><EventRecordID>1</EventRecordID><TimeCreated SystemTime="2026-11-24T10:00:00.000Z"/></System><EventData><Data Name="ServiceName">TestSvc</Data><Data Name="ImagePath">C:\Users\a\AppData\Local\Temp\svc.exe --password x</Data></EventData></Event>"#;
        let event = normalize_xml(xml, "System").expect("parse").expect("event");
        assert_eq!(event.kind, "service_installed");
        assert!(event.summary.contains("TestSvc"));
        assert!(event.fields["ImagePath"].contains("[REDACTED]"));
    }

    #[test]
    fn event_to_fact_preserves_identity_and_time() {
        let event = normalize_xml(FAILED_LOGON, "Security").unwrap().unwrap();
        let fact = event_to_fact(&event);
        assert_eq!(fact.kind, "logon_failed");
        assert_eq!(fact.account.as_deref(), Some("alice"));
        assert_eq!(fact.timestamp, event.timestamp);
    }
}
