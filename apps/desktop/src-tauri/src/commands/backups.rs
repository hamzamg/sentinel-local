use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::Serialize;
use tauri::{AppHandle, State};

use super::{CommandError, CommandResult, text};
use crate::state::{AppState, ensure_path_within};

const RESTORE_PHRASE: &str = "RESTORE LOCAL BACKUP";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_at: DateTime<Utc>,
}

#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> CommandResult<Vec<BackupEntry>> {
    let mut entries = Vec::new();
    for item in std::fs::read_dir(&state.paths.backups_dir)? {
        let item = item?;
        let path = item.path();
        if path.extension().and_then(|value| value.to_str()) != Some("db") {
            continue;
        }
        let metadata = std::fs::metadata(&path)?;
        let modified = metadata
            .modified()
            .map(DateTime::<Utc>::from)
            .unwrap_or_else(|_| Utc::now());
        entries.push(BackupEntry {
            name: path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_string(),
            path: path.to_string_lossy().to_string(),
            size_bytes: metadata.len(),
            modified_at: modified,
        });
    }
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.modified_at));
    Ok(entries)
}

#[tauri::command]
pub fn restore_backup(
    app: AppHandle,
    state: State<'_, AppState>,
    backup_file: String,
    confirmation: String,
) -> CommandResult<()> {
    let backup_file = text(&backup_file, 260)?;
    if confirmation.trim() != RESTORE_PHRASE {
        return Err(CommandError {
            code: "confirmation_required".into(),
            message: format!("type exactly: {RESTORE_PHRASE}"),
        });
    }
    let file_name = Path::new(&backup_file)
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| CommandError {
            code: "validation_error".into(),
            message: "backup file name is invalid".into(),
        })?;
    if file_name != backup_file {
        return Err(CommandError {
            code: "validation_error".into(),
            message: "only a backup file name from the backup directory is accepted".into(),
        });
    }
    let source = state.paths.backups_dir.join(file_name);
    ensure_path_within(&source, &state.paths.backups_dir)?;
    if !source.is_file() {
        return Err(CommandError {
            code: "not_found".into(),
            message: "backup file was not found".into(),
        });
    }

    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let mut safety: PathBuf = state
        .paths
        .backups_dir
        .join(format!("sentinel-pre-restore-{stamp}.db"));
    let mut attempt = 1;
    while safety.exists() {
        safety = state
            .paths
            .backups_dir
            .join(format!("sentinel-pre-restore-{stamp}-{attempt}.db"));
        attempt += 1;
    }
    state.storage.backup_to(&safety)?;
    state.storage.restore_from(&source)?;
    let detail = format!(
        "database restored from {}; safety copy {}",
        source.display(),
        safety.display()
    );
    if let Err(error) = state
        .storage
        .audit("local-user", "database.restore", &detail)
    {
        tracing::warn!(%error, "restore audit write failed");
    }
    app.restart();
}
