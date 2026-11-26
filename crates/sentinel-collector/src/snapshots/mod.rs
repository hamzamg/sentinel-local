#![allow(unused_imports)]

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sentinel_core::model::{DefenderStatus, Fact, FirewallProfile, HealthState, ProcessInfo};
use sentinel_core::time::now_utc;
use sentinel_core::{Result, SentinelError};
use sentinel_windows::{
    collect_command_lines, collect_defender, collect_drivers, collect_firewall, collect_network,
    collect_processes, collect_services, collect_startup, collect_system_status, collect_tasks,
    sha256_file, verify_signature,
};

use crate::{
    AlertNotification, COVERAGE_EVENTLOG, COVERAGE_NETWORK, COVERAGE_PERSISTENCE, COVERAGE_PROCESS,
    Collector, blocking, high_interest_process, source_state,
};

mod initial;
mod persistence;
mod processes;

impl Collector {
    pub(crate) async fn initial_snapshot(self: &Arc<Self>) -> Result<()> {
        let _ = self.reload_rules();

        let processes = match blocking(collect_processes).await {
            Ok(processes) => {
                for process in &processes {
                    self.storage.upsert_process(process, &self.boot_id, false)?;
                }
                *self.process_cache.write() = processes.clone();
                self.storage.mark_health(
                    "process",
                    HealthState::Healthy,
                    None,
                    COVERAGE_PROCESS,
                )?;
                processes
            }
            Err(error) => {
                self.set_health_error("process", &error, COVERAGE_PROCESS);
                Vec::new()
            }
        };

        let network_processes = processes.clone();
        match blocking(move || collect_network(&network_processes)).await {
            Ok(connections) => {
                for connection in &connections {
                    self.storage
                        .upsert_network(connection, &self.boot_id, false)?;
                }
                self.storage.mark_health(
                    "network",
                    HealthState::Healthy,
                    None,
                    COVERAGE_NETWORK,
                )?;
            }
            Err(error) => self.set_health_error("network", &error, COVERAGE_NETWORK),
        }

        self.initial_services().await;
        self.initial_persistence().await;
        self.initial_defender().await;
        self.initial_system().await;
        self.initial_firewall().await;

        if self.storage.baseline_summary()?.is_none() {
            match self.storage.create_baseline("Initial / Unreviewed") {
                Ok(baseline) => {
                    tracing::info!(
                        version = baseline.version,
                        items = baseline.item_count,
                        "initial baseline created"
                    );
                }
                Err(error) => {
                    self.storage.mark_health(
                        "baseline",
                        HealthState::Error,
                        Some(&error.to_string()),
                        "Baseline creation failed; no items are trusted.",
                    )?;
                }
            }
        }
        let _ = self.storage.mark_health(
            "ingest",
            HealthState::Healthy,
            None,
            "Bounded queue consumer is running.",
        );
        let _ = self.storage.mark_health(
            "storage",
            HealthState::Healthy,
            None,
            "SQLite WAL database is available.",
        );

        let _ = self.storage.mark_health(
            "reports",
            HealthState::Starting,
            None,
            "The report scheduler will generate the first report after startup.",
        );

        if let Ok(summary) = self
            .storage
            .prune(self.settings.read().retention_days, "system-startup")
        {
            tracing::info!(?summary, "retention pass completed");
        }
        Ok(())
    }

    pub(crate) async fn monitor_loop(self: Arc<Self>) {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut last_process = Instant::now();
        let mut last_network = Instant::now();
        let mut last_services = Instant::now();
        let mut last_persistence = Instant::now();
        let mut last_defender = Instant::now();
        let mut last_system = Instant::now();
        let mut last_reports = Instant::now() - Duration::from_secs(890);
        let mut last_retention = Instant::now();
        let mut last_checkpoint = Instant::now();
        let mut was_enabled = self.settings.read().monitoring_enabled;

        loop {
            interval.tick().await;
            if !self.running.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            let settings = self.settings.read().clone();
            if !settings.monitoring_enabled {
                if was_enabled {
                    for source in [
                        "process", "network", "services", "tasks", "startup", "drivers",
                        "defender", "system", "firewall",
                    ] {
                        let _ = self.storage.mark_health(
                            source,
                            HealthState::Disabled,
                            Some("monitoring paused by the user"),
                            "Monitoring is paused. No Windows setting was changed.",
                        );
                    }
                    was_enabled = false;
                }
                continue;
            }
            if !was_enabled {
                was_enabled = true;
                last_process = Instant::now() - Duration::from_secs(60);
            }

            if due(&mut last_process, settings.process_interval_seconds) {
                self.process_cycle().await;
            }
            if due(&mut last_network, settings.network_interval_seconds) {
                self.network_cycle().await;
            }
            if due(&mut last_services, settings.service_interval_seconds) {
                self.services_cycle().await;
            }
            if due(&mut last_persistence, settings.persistence_interval_seconds) {
                self.persistence_cycle().await;
            }
            if due(&mut last_defender, settings.defender_interval_seconds) {
                self.defender_cycle().await;
            }
            if due(&mut last_system, 60) {
                self.system_cycle().await;
            }
            if due(&mut last_reports, 900) {
                self.report_cycle().await;
            }
            if due(&mut last_checkpoint, 60)
                && let Err(error) = self.storage.checkpoint()
            {
                tracing::warn!(%error, "SQLite WAL checkpoint failed");
            }
            if due(&mut last_retention, 3_600) {
                self.retention_cycle().await;
            }
        }
    }
}

fn due(last: &mut Instant, seconds: u64) -> bool {
    if last.elapsed() >= Duration::from_secs(seconds.max(1)) {
        *last = Instant::now();
        true
    } else {
        false
    }
}

/// Notify the frontend/OS without leaking telemetry. Kept here so ingestion and
/// future rule-driven notifications share one shape.
pub(crate) fn notification_for(
    alert_id: i64,
    title: &str,
    body: &str,
    severity: sentinel_core::model::Severity,
) -> AlertNotification {
    AlertNotification {
        alert_id,
        title: title.to_string(),
        body: body.to_string(),
        severity,
    }
}

pub(crate) fn error_note(error: &SentinelError) -> String {
    format!("{}: {error}", source_state(error).as_str())
}

pub(crate) fn _coverage_eventlog() -> &'static str {
    COVERAGE_EVENTLOG
}
