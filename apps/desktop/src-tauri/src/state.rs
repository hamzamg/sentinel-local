use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicI64;

use parking_lot::RwLock;
use sentinel_collector::Collector;
use sentinel_core::model::AppSettings;
use sentinel_core::{Result, SentinelError};
use sentinel_reports::ReportService;
use sentinel_rules::RuleSet;
use sentinel_storage::Storage;
use tauri::Manager;

use crate::defaults::ensure_default_rules;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub database: PathBuf,
    pub reports_dir: PathBuf,
    pub exports_dir: PathBuf,
    pub backups_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub rules_dir: PathBuf,
    pub fallback_rules_dir: PathBuf,
}

impl AppPaths {
    pub fn resolve(app: &tauri::App) -> Result<Self> {
        // A local, explicit override for isolated tests and portable runs. The
        // value comes from the process environment, never from the WebView.
        let data_dir = match std::env::var_os("SENTINEL_DATA_DIR") {
            Some(value) if !value.is_empty() => {
                let path = PathBuf::from(value);
                if !path.is_absolute() {
                    return Err(SentinelError::Validation(
                        "SENTINEL_DATA_DIR must be an absolute path".into(),
                    ));
                }
                path
            }
            _ => app
                .path()
                .app_local_data_dir()
                .map_err(|error| SentinelError::Other(format!("app data directory: {error}")))?,
        };
        let reports_dir = data_dir.join("reports");
        let exports_dir = data_dir.join("exports");
        let backups_dir = data_dir.join("backups");
        let logs_dir = data_dir.join("logs");
        let rules_dir = data_dir.join("rules");
        let fallback_rules_dir = data_dir.join("rules-fallback");
        for directory in [
            &data_dir,
            &reports_dir,
            &exports_dir,
            &backups_dir,
            &logs_dir,
            &rules_dir,
            &fallback_rules_dir,
        ] {
            std::fs::create_dir_all(directory)?;
        }
        Ok(Self {
            database: data_dir.join(sentinel_core::DB_FILE_NAME),
            data_dir,
            reports_dir,
            exports_dir,
            backups_dir,
            logs_dir,
            rules_dir,
            fallback_rules_dir,
        })
    }
}

pub struct AppState {
    pub storage: Arc<Storage>,
    pub collector: Arc<Collector>,
    pub rules: Arc<RwLock<RuleSet>>,
    pub settings: Arc<RwLock<AppSettings>>,
    pub reports: Arc<ReportService>,
    pub paths: AppPaths,
    /// Alert id from the most recent notification. The frontend consumes it
    /// when the window next receives focus, which is the Windows click path.
    pub pending_alert: Arc<AtomicI64>,
    pub _log_guard: tracing_appender::non_blocking::WorkerGuard,
}

pub fn load_rules(paths: &AppPaths) -> Result<RuleSet> {
    ensure_default_rules(&paths.rules_dir)
        .map_err(|error| SentinelError::Other(format!("rules directory: {error}")))?;
    match RuleSet::load_dir(&paths.rules_dir) {
        Ok(rules) => Ok(rules),
        Err(first_error) => {
            tracing::warn!(%first_error, "user rule set failed to load; using built-in fallback");
            ensure_default_rules(&paths.fallback_rules_dir)
                .map_err(|error| SentinelError::Other(format!("fallback rules: {error}")))?;
            RuleSet::load_dir(&paths.fallback_rules_dir).map_err(|_| first_error)
        }
    }
}

pub fn ensure_path_within(path: &Path, root: &Path) -> Result<()> {
    let path = path
        .canonicalize()
        .map_err(|error| SentinelError::Validation(format!("path: {error}")))?;
    let root = root
        .canonicalize()
        .map_err(|error| SentinelError::Other(format!("root path: {error}")))?;
    if path.starts_with(&root) {
        Ok(())
    } else {
        Err(SentinelError::Validation(
            "requested path is outside the application data directory".into(),
        ))
    }
}
