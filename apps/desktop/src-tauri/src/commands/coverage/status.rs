use serde::Serialize;

use super::run_fixed_tool_capture;
use super::specs::{COVERAGE_SPECS, CoverageSpec};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageStatus {
    pub action: String,
    pub enabled: Option<bool>,
    pub detail: String,
}

impl CoverageStatus {
    pub(super) fn state_label(&self) -> &str {
        match self.enabled {
            Some(true) => "enabled",
            Some(false) => "disabled",
            None => "unknown",
        }
    }
}

fn parse_task_scheduler_enabled(text: &str) -> Option<bool> {
    let lower = text.to_lowercase();
    let (_, value) = lower.split_once("enabled:")?;
    let value = value.trim_start();
    if value.starts_with("true") {
        Some(true)
    } else if value.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn parse_audit_enabled(text: &str) -> Option<bool> {
    let lower = text.to_lowercase();
    if lower.contains("no auditing") {
        Some(false)
    } else if lower.contains("success") || lower.contains("failure") {
        Some(true)
    } else {
        None
    }
}

pub(super) fn read_coverage_status(spec: &CoverageSpec) -> CoverageStatus {
    if spec.tool == "auditpol.exe" && !sentinel_windows::is_user_admin() {
        return CoverageStatus {
            action: spec.action.to_string(),
            enabled: None,
            detail: "requires an elevated session to read the live audit policy".into(),
        };
    }
    match run_fixed_tool_capture(spec.tool, spec.query_args) {
        Ok(output) => {
            let text = format!("{}\n{}", output.stdout, output.stderr);
            let enabled = if spec.tool == "wevtutil.exe" {
                parse_task_scheduler_enabled(&text)
            } else {
                parse_audit_enabled(&text)
            };
            let first_line = text
                .lines()
                .find(|line| !line.trim().is_empty())
                .unwrap_or("");
            CoverageStatus {
                action: spec.action.to_string(),
                enabled,
                detail: format!(
                    "{}: {}",
                    spec.tool,
                    sentinel_core::util::truncate_chars(first_line.trim(), 240)
                ),
            }
        }
        Err(error) => CoverageStatus {
            action: spec.action.to_string(),
            enabled: None,
            detail: error.message,
        },
    }
}

pub(crate) fn coverage_statuses() -> Vec<CoverageStatus> {
    COVERAGE_SPECS.iter().map(read_coverage_status).collect()
}
