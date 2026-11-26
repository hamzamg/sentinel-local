use super::*;

#[tauri::command]
pub fn list_reports(state: State<'_, AppState>) -> CommandResult<Vec<ReportEntry>> {
    result(state.reports.list_reports())
}

#[tauri::command]
pub fn generate_report(
    state: State<'_, AppState>,
    kind: String,
    date: Option<String>,
) -> CommandResult<ReportEntry> {
    let kind = kind.to_ascii_lowercase();
    if kind != "daily" && kind != "weekly" {
        return Err(CommandError {
            code: "validation_error".into(),
            message: "report kind must be daily or weekly".into(),
        });
    }
    let date = match date {
        Some(value) => {
            NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").map_err(|_| CommandError {
                code: "validation_error".into(),
                message: "date must be YYYY-MM-DD".into(),
            })?
        }
        None => Local::now().date_naive(),
    };
    let entry = if kind == "daily" {
        result(state.reports.generate_daily(&state.storage, date))?
    } else {
        result(state.reports.generate_weekly(&state.storage, date))?
    };
    result(state.storage.audit(
        "local-user",
        "report.generate",
        &format!("{kind} report {} generated", entry.period),
    ))?;
    Ok(entry)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportContent {
    pub path: String,
    pub period: String,
    pub content: String,
}

#[tauri::command]
pub fn read_report(state: State<'_, AppState>, path: String) -> CommandResult<ReportContent> {
    let reports = result(state.reports.list_reports())?;
    let entry = reports
        .into_iter()
        .find(|entry| entry.path == path)
        .ok_or_else(|| CommandError {
            code: "not_found".into(),
            message: "report is not in the application reports directory".into(),
        })?;
    ensure_path_within(std::path::Path::new(&entry.path), &state.paths.reports_dir)?;
    let metadata = std::fs::metadata(&entry.path)?;
    if metadata.len() > 4 * 1024 * 1024 {
        return Err(CommandError {
            code: "validation_error".into(),
            message: "report file is unexpectedly large".into(),
        });
    }
    let content = std::fs::read_to_string(&entry.path)?;
    Ok(ReportContent {
        path: entry.path,
        period: entry.period,
        content,
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPreview {
    pub filename: String,
    pub content: String,
}

fn build_alert_export(state: &AppState, alert_id: i64) -> CommandResult<(String, String)> {
    if alert_id <= 0 {
        return Err(CommandError {
            code: "validation_error".into(),
            message: "invalid alert id".into(),
        });
    }
    let alert = result(state.storage.get_alert(alert_id))?;
    let filename = format!("INC-{alert_id:06}-evidence.json");
    let payload = serde_json::json!({
        "schemaVersion": "1.0",
        "application": sentinel_core::APP_NAME,
        "applicationVersion": env!("CARGO_PKG_VERSION"),
        "exportedAt": now_utc(),
        "disclaimer": "Observation-only evidence. A finding is not proof of compromise. Command-line secrets were redacted before storage.",
        "alert": alert,
    });
    let content = serde_json::to_string_pretty(&payload).map_err(|error| CommandError {
        code: "serialization_error".into(),
        message: error.to_string(),
    })?;
    Ok((filename, content))
}

#[tauri::command]
pub fn preview_alert_export(
    state: State<'_, AppState>,
    alert_id: i64,
) -> CommandResult<ExportPreview> {
    let (filename, content) = build_alert_export(&state, alert_id)?;
    Ok(ExportPreview { filename, content })
}

#[tauri::command]
pub fn save_alert_export(state: State<'_, AppState>, alert_id: i64) -> CommandResult<String> {
    let (filename, content) = build_alert_export(&state, alert_id)?;
    let mut path = state.paths.exports_dir.join(&filename);
    if path.exists() {
        let suffix = Utc::now().format("%Y%m%d-%H%M%S");
        path = state
            .paths
            .exports_dir
            .join(format!("INC-{alert_id:06}-evidence-{suffix}.json"));
    }
    std::fs::write(&path, content)?;
    result(state.storage.audit(
        "local-user",
        "evidence.export",
        &format!("alert {alert_id} exported as {}", path.display()),
    ))?;
    Ok(path.to_string_lossy().to_string())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub path: String,
    pub size_bytes: u64,
}

#[tauri::command]
pub fn backup_database(state: State<'_, AppState>) -> CommandResult<BackupResult> {
    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let mut path = state
        .paths
        .backups_dir
        .join(format!("sentinel-backup-{stamp}.db"));
    let mut attempt = 1;
    while path.exists() {
        path = state
            .paths
            .backups_dir
            .join(format!("sentinel-backup-{stamp}-{attempt}.db"));
        attempt += 1;
    }
    let size = result(state.storage.backup_to(&path))?;
    result(state.storage.audit(
        "local-user",
        "backup.create",
        &format!("database backup written to {}", path.display()),
    ))?;
    Ok(BackupResult {
        path: path.to_string_lossy().to_string(),
        size_bytes: size,
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditEntry {
    pub timestamp: String,
    pub actor: String,
    pub action: String,
    pub detail: String,
}

#[tauri::command]
pub fn get_audit_log(state: State<'_, AppState>) -> CommandResult<Vec<AuditEntry>> {
    let entries = result(state.storage.audit_entries(200))?;
    Ok(entries
        .into_iter()
        .map(|(timestamp, actor, action, detail)| AuditEntry {
            timestamp,
            actor,
            action,
            detail,
        })
        .collect())
}
