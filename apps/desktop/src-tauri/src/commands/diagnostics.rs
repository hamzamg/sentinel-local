use sentinel_core::model::{AppSettings, SourceHealth, SystemStatus};
use sentinel_core::time::now_utc;
use serde::Serialize;
use tauri::State;

use super::{CommandResult, result};
use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticAudit {
    pub timestamp: String,
    pub action: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticBundle {
    pub schema_version: String,
    pub generated_at: String,
    pub app_version: String,
    pub os_name: Option<String>,
    pub build: Option<String>,
    pub is_admin: bool,
    pub secure_boot: Option<bool>,
    pub uac_enabled: Option<bool>,
    pub sysmon_present: bool,
    pub security_log_readable: bool,
    pub monitoring_enabled: bool,
    pub rule_count: usize,
    pub data_dir: String,
    pub database_path: String,
    pub database_integrity: Option<String>,
    pub settings: AppSettings,
    pub sources: Vec<SourceHealth>,
    pub coverage: Vec<super::coverage::CoverageStatus>,
    pub recent_audit_actions: Vec<DiagnosticAudit>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticResult {
    pub path: String,
    pub size_bytes: u64,
}

#[tauri::command]
pub fn export_diagnostics(state: State<'_, AppState>) -> CommandResult<DiagnosticResult> {
    let system: Option<SystemStatus> = result(state.storage.get_latest_snapshot("system"))?;
    let audit = result(state.storage.audit_entries(20))?
        .into_iter()
        .map(|(timestamp, _actor, action, _detail)| DiagnosticAudit { timestamp, action })
        .collect();
    let bundle = DiagnosticBundle {
        schema_version: "1.0".into(),
        generated_at: now_utc().to_rfc3339(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        os_name: system.as_ref().map(|value| value.os_name.clone()),
        build: system.as_ref().map(|value| value.build.clone()),
        is_admin: sentinel_windows::is_user_admin(),
        secure_boot: system.as_ref().and_then(|value| value.secure_boot),
        uac_enabled: system.as_ref().and_then(|value| value.uac_enabled),
        sysmon_present: state.collector.sysmon_present(),
        security_log_readable: system
            .as_ref()
            .map(|value| value.security_log_readable)
            .unwrap_or(false),
        monitoring_enabled: state.collector.is_monitoring_enabled(),
        rule_count: state.rules.read().enabled_count(),
        data_dir: state.paths.data_dir.to_string_lossy().to_string(),
        database_path: state.paths.database.to_string_lossy().to_string(),
        database_integrity: result(state.storage.integrity_check()).ok(),
        settings: state.settings.read().clone(),
        sources: result(state.storage.list_health())?,
        coverage: super::coverage::coverage_statuses(),
        recent_audit_actions: audit,
    };
    let stamp = now_utc().format("%Y%m%d-%H%M%S");
    let mut path = state
        .paths
        .exports_dir
        .join(format!("sentinel-diagnostics-{stamp}.json"));
    let mut attempt = 1;
    while path.exists() {
        path = state
            .paths
            .exports_dir
            .join(format!("sentinel-diagnostics-{stamp}-{attempt}.json"));
        attempt += 1;
    }
    let content = serde_json::to_string_pretty(&bundle).map_err(|error| super::CommandError {
        code: "serialization_error".into(),
        message: error.to_string(),
    })?;
    std::fs::write(&path, content)?;
    let size_bytes = std::fs::metadata(&path)?.len();
    result(state.storage.audit(
        "local-user",
        "diagnostics.export",
        &format!("diagnostics bundle written to {}", path.display()),
    ))?;
    Ok(DiagnosticResult {
        path: path.to_string_lossy().to_string(),
        size_bytes,
    })
}
