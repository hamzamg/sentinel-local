#![allow(unused_imports)]

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use chrono::{DateTime, Utc};
use sentinel_core::model::{
    DefenderStatus, DefenderThreat, DriverInfo, FirewallProfile, ScheduledTaskInfo, ServiceInfo,
    SignatureInfo, SystemStatus,
};
use sentinel_core::paths::expand_env_vars;
use sentinel_core::redact::redact_text;
use sentinel_core::time::{now_utc, parse_db_time};
use sentinel_core::{Result, SentinelError};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wait_timeout::ChildExt;
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2, NET_FW_ACTION_ALLOW, NET_FW_PROFILE2_DOMAIN, NET_FW_PROFILE2_PRIVATE,
    NET_FW_PROFILE2_PUBLIC, NetFwPolicy2,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};

use crate::verify_signatures_cached;

const POWERSHELL_TIMEOUT: Duration = Duration::from_secs(45);

pub(crate) fn run_powershell(script: &str) -> Result<String> {
    let system_powershell = Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
    let executable = if system_powershell.is_file() {
        system_powershell.to_path_buf()
    } else {
        Path::new("powershell.exe").to_path_buf()
    };
    let command_text = format!(
        "$ProgressPreference='SilentlyContinue';[Console]::OutputEncoding=[System.Text.Encoding]::UTF8;{script}"
    );
    let mut command = Command::new(executable);
    // Windows PowerShell must not inherit a PowerShell 7-only PSModulePath:
    // the 5.1 engine can otherwise fail to load Microsoft.PowerShell.Security.
    let mut module_path = Vec::new();
    if let Ok(windir) = std::env::var("WINDIR") {
        module_path.push(format!(r"{windir}\System32\WindowsPowerShell\v1.0\Modules"));
    }
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        module_path.push(format!(r"{program_files}\WindowsPowerShell\Modules"));
    }
    if !module_path.is_empty() {
        command.env("PSModulePath", module_path.join(";"));
    }
    command
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
        ])
        .arg(command_text)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|error| SentinelError::Collector(format!("PowerShell start failed: {error}")))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| SentinelError::Collector("PowerShell stdout unavailable".into()))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| SentinelError::Collector("PowerShell stderr unavailable".into()))?;
    let stdout_reader = std::thread::spawn(move || {
        let mut buffer = String::new();
        let _ = stdout.read_to_string(&mut buffer);
        buffer
    });
    let stderr_reader = std::thread::spawn(move || {
        let mut buffer = String::new();
        let _ = stderr.read_to_string(&mut buffer);
        buffer
    });

    let status = match child.wait_timeout(POWERSHELL_TIMEOUT) {
        Ok(Some(status)) => status,
        Ok(None) => {
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            return Err(SentinelError::Collector(format!(
                "PowerShell adapter timed out after {} seconds",
                POWERSHELL_TIMEOUT.as_secs()
            )));
        }
        Err(error) => {
            let _ = child.kill();
            return Err(SentinelError::Collector(format!(
                "PowerShell wait failed: {error}"
            )));
        }
    };
    let stdout = stdout_reader.join().unwrap_or_default();
    let stderr = stderr_reader.join().unwrap_or_default();
    if !status.success() {
        let detail = stderr.trim();
        return Err(SentinelError::Collector(if detail.is_empty() {
            format!("PowerShell adapter exited with {status}")
        } else {
            format!(
                "PowerShell adapter exited with {status}: {}",
                sentinel_core::util::truncate_chars(detail, 500)
            )
        }));
    }
    let stdout = stdout.trim().to_string();
    if stdout.is_empty() {
        return Err(SentinelError::Collector(format!(
            "PowerShell adapter returned no data: {}",
            sentinel_core::util::truncate_chars(stderr.trim(), 300)
        )));
    }
    Ok(stdout)
}

fn parse_json_items<T: DeserializeOwned>(raw: &str) -> Result<Vec<T>> {
    let value: Value = serde_json::from_str(raw)
        .map_err(|error| SentinelError::Collector(format!("adapter JSON parse failed: {error}")))?;
    match value {
        Value::Array(items) => items
            .into_iter()
            .map(|item| {
                serde_json::from_value(item).map_err(|error| {
                    SentinelError::Collector(format!("adapter item parse: {error}"))
                })
            })
            .collect(),
        Value::Null => Ok(Vec::new()),
        other => Ok(vec![serde_json::from_value(other).map_err(|error| {
            SentinelError::Collector(format!("adapter object parse: {error}"))
        })?]),
    }
}

mod command_lines;
mod defender;
mod drivers;
mod firewall;
mod services;
mod system;
mod tasks;

pub use command_lines::*;
pub use defender::*;
pub use drivers::*;
pub(crate) use firewall::collect_firewall_com;
pub use firewall::*;
pub use services::*;
pub use system::*;
pub use tasks::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_quoted_and_unquoted_executable() {
        let (path, _) = parse_command_line(Some(r#""C:\Program Files\App\app.exe" --run"#));
        assert_eq!(path.as_deref(), Some(r"C:\Program Files\App\app.exe"));
        let (path, _) = parse_command_line(Some(r#"C:\Windows\System32\svchost.exe -k netsvcs"#));
        assert_eq!(path.as_deref(), Some(r"C:\Windows\System32\svchost.exe"));
    }

    #[test]
    fn firewall_com_reports_three_profiles() {
        let profiles = collect_firewall_com().expect("native firewall COM policy");
        assert_eq!(profiles.len(), 3);
        assert!(profiles.iter().any(|profile| profile.name == "Domain"));
        assert!(profiles.iter().any(|profile| profile.name == "Private"));
        assert!(profiles.iter().any(|profile| profile.name == "Public"));
    }

    #[test]
    fn redacts_arguments_but_keeps_executable() {
        let (_, redacted) = parse_command_line(Some(r#""C:\App\app.exe" --password hunter2"#));
        let redacted = redacted.expect("redacted line");
        assert!(!redacted.contains("hunter2"));
        assert!(redacted.contains("app.exe"));
    }
}
