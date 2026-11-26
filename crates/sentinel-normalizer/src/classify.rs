use std::collections::BTreeMap;

use crate::fields::field;

pub(crate) fn classify_native(
    channel: &str,
    provider: &str,
    event_id: u32,
    fields: &BTreeMap<String, String>,
) -> (String, String) {
    let process = field(
        fields,
        &["NewProcessName", "ProcessName", "ImageFileName", "Image"],
    )
    .unwrap_or_else(|| "unknown process".to_string());
    let account = field(
        fields,
        &["TargetUserName", "SubjectUserName", "AccountName"],
    )
    .unwrap_or_else(|| "unknown account".to_string());
    let service = field(fields, &["ServiceName"]).unwrap_or_else(|| "unknown service".to_string());
    let target = field(fields, &["TargetObject", "ObjectName", "TargetFilename"]);

    let security = channel.eq_ignore_ascii_case("Security");
    if security {
        return match event_id {
            1102 => (
                "security_log_cleared".to_string(),
                "Security event log was cleared".to_string(),
            ),
            4719 => (
                "audit_policy_changed".to_string(),
                "Audit policy was changed".to_string(),
            ),
            4624 => (
                "logon_success".to_string(),
                format!("Logon succeeded for {account}"),
            ),
            4625 => (
                "logon_failed".to_string(),
                format!("Logon failed for {account}"),
            ),
            4634 => ("logoff".to_string(), format!("Logoff for {account}")),
            4648 => (
                "explicit_credentials".to_string(),
                format!("Explicit credentials used by {account}"),
            ),
            4672 => (
                "special_privileges".to_string(),
                format!("Special privileges assigned to {account}"),
            ),
            4688 => (
                "process_created_event".to_string(),
                format!("Process created: {process}"),
            ),
            4697 => (
                "service_installed_security".to_string(),
                format!("Service installed: {service}"),
            ),
            4720 => (
                "user_account_created".to_string(),
                format!("User account created: {account}"),
            ),
            4728 | 4732 | 4756 => (
                "group_membership_changed".to_string(),
                format!("Group membership changed for {account}"),
            ),
            _ => (
                format!("security_event_{event_id}"),
                format!("Security event {event_id}"),
            ),
        };
    }

    if provider.contains("Windows Defender") || provider.contains("Windows-Defender") {
        return match event_id {
            1116 | 1117 => (
                "defender_detection".to_string(),
                format!(
                    "Defender detection: {}",
                    field(fields, &["Threat Name", "ThreatName"])
                        .unwrap_or_else(|| "unnamed threat".into())
                ),
            ),
            5007 => (
                "defender_configuration_changed".to_string(),
                "Defender configuration changed".to_string(),
            ),
            _ => (
                format!("defender_event_{event_id}"),
                format!("Defender event {event_id}"),
            ),
        };
    }

    if provider.contains("PowerShell") {
        return match event_id {
            4103 => (
                "powershell_module_log".to_string(),
                "PowerShell module logging event".to_string(),
            ),
            4104 => (
                "powershell_script_block".to_string(),
                "PowerShell script block logged".to_string(),
            ),
            _ => (
                format!("powershell_event_{event_id}"),
                format!("PowerShell event {event_id}"),
            ),
        };
    }

    if provider.contains("WMI-Activity") || channel.contains("WMI-Activity") {
        return match event_id {
            5857 | 5858 | 5860 | 5861 => (
                "wmi_activity".to_string(),
                format!("WMI activity event {event_id}"),
            ),
            _ => (
                format!("wmi_event_{event_id}"),
                format!("WMI event {event_id}"),
            ),
        };
    }

    match event_id {
        104 => (
            "log_cleared".to_string(),
            "A Windows event log was cleared".to_string(),
        ),
        7045 => (
            "service_installed".to_string(),
            format!("Service installed: {service}"),
        ),
        7034 => (
            "service_crashed".to_string(),
            format!("Service terminated unexpectedly: {service}"),
        ),
        7036 => (
            "service_state_changed".to_string(),
            format!("Service state changed: {service}"),
        ),
        7040 => (
            "service_start_type_changed".to_string(),
            format!("Service start type changed: {service}"),
        ),
        1001 => (
            "system_bugcheck".to_string(),
            "System bugcheck / crash event".to_string(),
        ),
        _ => {
            if let Some(target) = target {
                (
                    format!("native_event_{event_id}"),
                    format!("Windows event {event_id}: {target}"),
                )
            } else {
                (
                    format!("native_event_{event_id}"),
                    format!("Windows event {event_id}"),
                )
            }
        }
    }
}
