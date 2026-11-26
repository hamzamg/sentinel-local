#![forbid(unsafe_code)]

//! Sysmon XML understanding for Sentinel Local.
//!
//! This crate never installs or configures Sysmon. It parses only events that
//! already exist in the operational channel.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use sentinel_core::redact::redact_text;
use sentinel_core::{Result, SentinelError};

pub const SYSMON_CHANNEL: &str = "Microsoft-Windows-Sysmon/Operational";
pub const SYSMON_PROVIDER: &str = "Microsoft-Windows-Sysmon";

#[derive(Debug, Clone)]
pub struct SysmonEvent {
    pub record_id: Option<i64>,
    pub event_id: u32,
    pub timestamp: DateTime<Utc>,
    pub computer: String,
    pub kind: String,
    pub summary: String,
    pub fields: BTreeMap<String, String>,
    pub process_guid: Option<String>,
    pub process_id: Option<u32>,
    pub image: Option<String>,
    pub command_line: Option<String>,
    pub parent_process_id: Option<u32>,
    pub parent_image: Option<String>,
    pub user: Option<String>,
    pub remote_ip: Option<String>,
    pub remote_port: Option<u16>,
    pub target: Option<String>,
    pub service_name: Option<String>,
    pub hashes: Option<String>,
    pub signature: Option<String>,
    pub signed: Option<String>,
}

pub fn is_sysmon_channel(channel: &str) -> bool {
    channel.eq_ignore_ascii_case(SYSMON_CHANNEL)
}

pub fn parse_sysmon(xml: &str) -> Result<Option<SysmonEvent>> {
    let document = roxmltree::Document::parse(xml)
        .map_err(|error| SentinelError::Validation(format!("Sysmon XML: {error}")))?;
    let root = document.root_element();
    let system = root
        .children()
        .find(|node| node.is_element() && node.has_tag_name("System"))
        .or_else(|| root.descendants().find(|node| node.has_tag_name("System")));
    let Some(system) = system else {
        return Ok(None);
    };
    let provider = child_text(system, "Provider").unwrap_or_default();
    let channel = child_text(system, "Channel").unwrap_or_default();
    if !is_sysmon_channel(&channel) && !provider.contains("Sysmon") {
        return Ok(None);
    }
    let event_id = child_text(system, "EventID")
        .and_then(|value| value.trim().parse::<u32>().ok())
        .ok_or_else(|| SentinelError::Validation("Sysmon event has no EventID".into()))?;
    let record_id = child_text(system, "EventRecordID").and_then(|value| value.trim().parse().ok());
    let computer = child_text(system, "Computer").unwrap_or_default();
    let timestamp = system
        .children()
        .find(|node| node.has_tag_name("TimeCreated"))
        .and_then(|node| node.attribute("SystemTime"))
        .and_then(parse_time)
        .unwrap_or_else(Utc::now);

    let mut fields = BTreeMap::new();
    if let Some(event_data) = root
        .descendants()
        .find(|node| node.has_tag_name("EventData"))
    {
        for data in event_data
            .children()
            .filter(|node| node.has_tag_name("Data"))
        {
            if let Some(name) = data.attribute("Name") {
                let value = data.text().unwrap_or("").trim();
                if !value.is_empty() {
                    fields.insert(name.to_string(), value.to_string());
                }
            }
        }
    }

    let command_line = fields.get("CommandLine").map(|value| redact_text(value));
    if let Some(value) = fields.get_mut("CommandLine") {
        *value = redact_text(value);
    }
    let command_line = fields.get("CommandLine").cloned().or(command_line);
    let (kind, summary) = describe(event_id, &fields);
    let event = SysmonEvent {
        record_id,
        event_id,
        timestamp,
        computer,
        kind,
        summary,
        process_guid: fields.get("ProcessGuid").cloned(),
        process_id: fields
            .get("ProcessId")
            .and_then(|value| value.trim().parse().ok()),
        image: fields.get("Image").cloned(),
        command_line,
        parent_process_id: fields
            .get("ParentProcessId")
            .and_then(|value| value.trim().parse().ok()),
        parent_image: fields.get("ParentImage").cloned(),
        user: fields.get("User").cloned(),
        remote_ip: fields
            .get("DestinationIp")
            .cloned()
            .or_else(|| fields.get("RemoteIp").cloned()),
        remote_port: fields
            .get("DestinationPort")
            .or_else(|| fields.get("RemotePort"))
            .and_then(|value| value.trim().parse().ok()),
        target: fields
            .get("TargetFilename")
            .cloned()
            .or_else(|| fields.get("TargetObject").cloned()),
        service_name: fields.get("ServiceName").cloned(),
        hashes: fields.get("Hashes").cloned(),
        signature: fields.get("Signature").cloned(),
        signed: fields.get("Signed").cloned(),
        fields,
    };
    Ok(Some(event))
}

fn describe(event_id: u32, fields: &BTreeMap<String, String>) -> (String, String) {
    let image = fields
        .get("Image")
        .map(String::as_str)
        .unwrap_or("unknown image");
    let target = fields
        .get("TargetFilename")
        .or_else(|| fields.get("TargetObject"))
        .map(String::as_str)
        .unwrap_or("unknown target");
    match event_id {
        1 => (
            "process_created_event".to_string(),
            format!("Sysmon process create: {image}"),
        ),
        3 => (
            "network_connected_event".to_string(),
            format!(
                "Sysmon network connect: {image} -> {}:{}",
                fields
                    .get("DestinationIp")
                    .map(String::as_str)
                    .unwrap_or("?"),
                fields
                    .get("DestinationPort")
                    .map(String::as_str)
                    .unwrap_or("?")
            ),
        ),
        6 => (
            "driver_loaded_event".to_string(),
            format!(
                "Sysmon driver load: {}",
                fields
                    .get("ImageLoaded")
                    .map(String::as_str)
                    .unwrap_or(image)
            ),
        ),
        11 => (
            "file_created_event".to_string(),
            format!("Sysmon file create: {target}"),
        ),
        12 => (
            "registry_object_created".to_string(),
            format!("Sysmon registry object create: {target}"),
        ),
        13 => (
            "registry_value_set".to_string(),
            format!("Sysmon registry value set: {target}"),
        ),
        14 => (
            "registry_key_deleted".to_string(),
            format!("Sysmon registry key delete: {target}"),
        ),
        19 => (
            "wmi_filter_created".to_string(),
            "Sysmon WMI event filter registered".to_string(),
        ),
        20 => (
            "wmi_consumer_created".to_string(),
            "Sysmon WMI consumer registered".to_string(),
        ),
        21 => (
            "wmi_binding_created".to_string(),
            "Sysmon WMI filter/consumer binding registered".to_string(),
        ),
        22 => (
            "dns_query".to_string(),
            format!(
                "Sysmon DNS query: {}",
                fields.get("QueryName").map(String::as_str).unwrap_or("?")
            ),
        ),
        25 => (
            "process_tampering".to_string(),
            format!("Sysmon process tampering: {image}"),
        ),
        other => (
            format!("sysmon_event_{other}"),
            format!("Sysmon event {other}"),
        ),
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

    const FIXTURE: &str = r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">
      <System>
        <Provider Name="Microsoft-Windows-Sysmon" Guid="{5770385F-C22A-43E0-BF4C-06F5698FFBD9}"/>
        <EventID>1</EventID>
        <Channel>Microsoft-Windows-Sysmon/Operational</Channel>
        <Computer>test-host</Computer>
        <EventRecordID>42</EventRecordID>
        <TimeCreated SystemTime="2026-11-24T10:00:00.000Z"/>
      </System>
      <EventData>
        <Data Name="ProcessGuid">{11111111-1111-1111-1111-111111111111}</Data>
        <Data Name="ProcessId">4242</Data>
        <Data Name="Image">C:\Users\analyst\AppData\Local\Temp\sample.exe</Data>
        <Data Name="CommandLine">sample.exe --password hunter2</Data>
        <Data Name="ParentProcessId">100</Data>
        <Data Name="User">TEST\analyst</Data>
      </EventData>
    </Event>"#;

    #[test]
    fn parses_process_create_and_redacts_command_line() {
        let event = parse_sysmon(FIXTURE).expect("parse").expect("sysmon");
        assert_eq!(event.event_id, 1);
        assert_eq!(event.record_id, Some(42));
        assert_eq!(event.kind, "process_created_event");
        assert_eq!(event.process_id, Some(4242));
        assert!(
            !event
                .command_line
                .as_deref()
                .unwrap_or("")
                .contains("hunter2")
        );
        assert!(
            event
                .command_line
                .as_deref()
                .unwrap_or("")
                .contains("[REDACTED]")
        );
    }

    #[test]
    fn ignores_non_sysmon_events() {
        let xml = r#"<Event><System><Provider Name="Other"/><EventID>1</EventID><Channel>System</Channel></System></Event>"#;
        assert!(parse_sysmon(xml).expect("parse").is_none());
    }
}
