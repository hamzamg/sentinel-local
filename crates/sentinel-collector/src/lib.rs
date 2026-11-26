#![forbid(unsafe_code)]

//! Collector supervision, bounded ingestion, health and report scheduling.

mod eventlogs;
mod ingest;
mod snapshots;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use parking_lot::{Mutex, RwLock};
use sentinel_core::error::{Result, SentinelError};
use sentinel_core::model::{AppSettings, Fact, HealthState, Severity};
use sentinel_reports::ReportService;
use sentinel_rules::RuleSet;
use sentinel_storage::Storage;
use tokio::sync::mpsc;

pub struct AlertNotification {
    pub alert_id: i64,
    pub title: String,
    pub body: String,
    pub severity: Severity,
}

pub type NotifyFn = Arc<dyn Fn(AlertNotification) + Send + Sync>;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshSummary {
    pub event_records: u64,
    pub completed_at: chrono::DateTime<chrono::Utc>,
}

pub struct Collector {
    pub(crate) storage: Arc<Storage>,
    pub(crate) rules: Arc<RwLock<RuleSet>>,
    pub(crate) settings: Arc<RwLock<AppSettings>>,
    pub(crate) reports: Arc<ReportService>,
    pub(crate) rules_dir: PathBuf,
    pub(crate) notify: NotifyFn,
    pub(crate) sender: mpsc::Sender<Fact>,
    receiver: Mutex<Option<mpsc::Receiver<Fact>>>,
    pub(crate) running: Arc<AtomicBool>,
    pub(crate) sysmon_present: Arc<AtomicBool>,
    pub(crate) process_cache: Arc<RwLock<Vec<sentinel_core::model::ProcessInfo>>>,
    pub(crate) boot_id: String,
}

impl Collector {
    pub fn new(
        storage: Arc<Storage>,
        rules: Arc<RwLock<RuleSet>>,
        settings: Arc<RwLock<AppSettings>>,
        reports: Arc<ReportService>,
        rules_dir: PathBuf,
        notify: NotifyFn,
    ) -> Arc<Self> {
        let (sender, receiver) = mpsc::channel(2_048);
        Arc::new(Self {
            storage,
            rules,
            settings,
            reports,
            rules_dir,
            notify,
            sender,
            receiver: Mutex::new(Some(receiver)),
            running: Arc::new(AtomicBool::new(false)),
            sysmon_present: Arc::new(AtomicBool::new(false)),
            process_cache: Arc::new(RwLock::new(Vec::new())),
            boot_id: sentinel_windows::boot_id(),
        })
    }

    /// Start background collection. Idempotent: a second call is ignored.
    pub fn start(self: &Arc<Self>) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        if let Some(receiver) = self.receiver.lock().take() {
            let collector = Arc::clone(self);
            tokio::spawn(async move {
                collector.ingest_loop(receiver).await;
            });
        }
        let collector = Arc::clone(self);
        tokio::spawn(async move {
            if let Err(error) = collector.initial_snapshot().await {
                tracing::warn!(%error, "initial snapshot failed");
                let _ = collector.storage.mark_health(
                    "system",
                    HealthState::Error,
                    Some(&error.to_string()),
                    "Initial snapshot failed; the application remains in read-only mode.",
                );
            }
            collector.spawn_event_log_tasks();
            collector.monitor_loop().await;
        });
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        let sources = [
            "process", "network", "services", "tasks", "startup", "drivers", "defender", "system",
            "firewall", "reports",
        ];
        for source in sources {
            let _ = self.storage.mark_health(
                source,
                HealthState::Disabled,
                Some("monitoring stopped by the user"),
                "Monitoring is paused. No Windows setting was changed.",
            );
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn is_monitoring_enabled(&self) -> bool {
        self.settings.read().monitoring_enabled
    }

    pub fn sysmon_present(&self) -> bool {
        self.sysmon_present.load(Ordering::SeqCst)
    }

    pub fn update_settings(&self, settings: AppSettings) {
        let settings = settings.validated();
        *self.settings.write() = settings;
    }

    pub fn reload_rules(&self) -> Result<usize> {
        match RuleSet::load_dir(&self.rules_dir) {
            Ok(rules) => {
                let count = rules.enabled_count();
                for rule in &rules.rules {
                    let sources = serde_json::to_string(&rule.data_sources)?;
                    let hash = sentinel_core::util::stable_key(&[
                        &rule.id,
                        &rule.name,
                        &rule.description,
                        &rule.severity,
                        &rule.version.to_string(),
                    ]);
                    self.storage.save_detection_rule(
                        &rule.id,
                        &rule.name,
                        rule.version,
                        &rule.severity,
                        &sources,
                        &hash,
                        rule.enabled,
                    )?;
                }
                *self.rules.write() = rules;
                let _ = self.storage.mark_health(
                    "rules",
                    HealthState::Healthy,
                    None,
                    &format!("{} enabled declarative rules loaded", count),
                );
                Ok(count)
            }
            Err(error) => {
                let _ = self.storage.mark_health(
                    "rules",
                    HealthState::Error,
                    Some(&error.to_string()),
                    "Rules failed to load; existing rules remain active.",
                );
                Err(error)
            }
        }
    }

    pub fn set_health_error(&self, source: &str, error: &SentinelError, coverage: &str) {
        let state = match error {
            SentinelError::PermissionDenied(_) => HealthState::Unauthorized,
            SentinelError::Unsupported(_) => HealthState::Unavailable,
            _ => HealthState::Error,
        };
        let _ = self
            .storage
            .mark_health(source, state, Some(&error.to_string()), coverage);
    }

    pub fn emit(&self, fact: Fact) {
        match self.sender.try_send(fact) {
            Ok(()) => {}
            Err(mpsc::error::TrySendError::Full(_)) => {
                let _ = self.storage.record_dropped("ingest", 1);
                let _ = self.storage.mark_health(
                    "ingest",
                    HealthState::Degraded,
                    Some("ingestion queue full; events were dropped"),
                    "Bounded queue prevents memory growth. Dropped events are counted.",
                );
            }
            Err(mpsc::error::TrySendError::Closed(_)) => {
                let _ = self.storage.mark_health(
                    "ingest",
                    HealthState::Error,
                    Some("ingestion consumer stopped"),
                    "No queue consumer is running.",
                );
            }
        }
    }

    pub fn sender(&self) -> mpsc::Sender<Fact> {
        self.sender.clone()
    }
}

pub(crate) async fn blocking<T, F>(action: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    tokio::task::spawn_blocking(action)
        .await
        .map_err(|error| SentinelError::Collector(format!("collector task join failed: {error}")))?
}

pub(crate) fn source_state(error: &SentinelError) -> HealthState {
    match error {
        SentinelError::PermissionDenied(_) => HealthState::Unauthorized,
        SentinelError::Unsupported(_) => HealthState::Unavailable,
        _ => HealthState::Error,
    }
}

pub(crate) fn high_interest_process(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "powershell.exe"
            | "pwsh.exe"
            | "powershell_ise.exe"
            | "wscript.exe"
            | "cscript.exe"
            | "mshta.exe"
            | "cmd.exe"
            | "rundll32.exe"
            | "regsvr32.exe"
            | "certutil.exe"
            | "bitsadmin.exe"
            | "msbuild.exe"
            | "installutil.exe"
    )
}

pub(crate) const COVERAGE_PROCESS: &str = "Snapshot polling; short-lived processes can be missed. Command lines are read for selected new processes only.";
pub(crate) const COVERAGE_NETWORK: &str =
    "Snapshot polling; very short connections can be missed. No packet payloads are collected.";
pub(crate) const COVERAGE_PERSISTENCE: &str =
    "Periodic read-only snapshot; creator attribution is not available without event auditing.";
pub(crate) const COVERAGE_EVENTLOG: &str =
    "Event log records are read with a persisted record-ID checkpoint.";
