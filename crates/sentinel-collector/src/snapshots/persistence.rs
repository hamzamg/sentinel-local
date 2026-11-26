use super::*;

impl Collector {
    pub(crate) async fn services_cycle(self: &Arc<Self>) {
        match blocking(collect_services).await {
            Ok(items) => match self.storage.sync_services(&items, true) {
                Ok(facts) => {
                    for fact in facts {
                        self.emit(fact);
                    }
                    let _ = self.storage.mark_health(
                        "services",
                        HealthState::Healthy,
                        None,
                        COVERAGE_PERSISTENCE,
                    );
                }
                Err(error) => self.set_health_error("services", &error, COVERAGE_PERSISTENCE),
            },
            Err(error) => self.set_health_error("services", &error, COVERAGE_PERSISTENCE),
        }
    }

    pub(crate) async fn persistence_cycle(self: &Arc<Self>) {
        match blocking(collect_tasks).await {
            Ok(items) => match self.storage.sync_tasks(&items, true) {
                Ok(facts) => {
                    for fact in facts {
                        self.emit(fact);
                    }
                    let _ = self.storage.mark_health(
                        "tasks",
                        HealthState::Healthy,
                        None,
                        COVERAGE_PERSISTENCE,
                    );
                }
                Err(error) => self.set_health_error("tasks", &error, COVERAGE_PERSISTENCE),
            },
            Err(error) => self.set_health_error("tasks", &error, COVERAGE_PERSISTENCE),
        }
        match blocking(collect_startup).await {
            Ok(items) => match self.storage.sync_startup(&items, true) {
                Ok(facts) => {
                    for fact in facts {
                        self.emit(fact);
                    }
                    let _ = self.storage.mark_health(
                        "startup",
                        HealthState::Healthy,
                        None,
                        COVERAGE_PERSISTENCE,
                    );
                }
                Err(error) => self.set_health_error("startup", &error, COVERAGE_PERSISTENCE),
            },
            Err(error) => self.set_health_error("startup", &error, COVERAGE_PERSISTENCE),
        }
        match blocking(collect_drivers).await {
            Ok(items) => match self.storage.sync_drivers(&items, true) {
                Ok(facts) => {
                    for fact in facts {
                        self.emit(fact);
                    }
                    let _ = self.storage.mark_health(
                        "drivers",
                        HealthState::Healthy,
                        None,
                        COVERAGE_PERSISTENCE,
                    );
                }
                Err(error) => self.set_health_error("drivers", &error, COVERAGE_PERSISTENCE),
            },
            Err(error) => self.set_health_error("drivers", &error, COVERAGE_PERSISTENCE),
        }
    }

    pub(crate) async fn defender_cycle(self: &Arc<Self>) {
        match blocking(collect_defender).await {
            Ok(status) => {
                let previous: Option<DefenderStatus> =
                    self.storage.get_latest_snapshot("defender").ok().flatten();
                if let Some(previous) = previous
                    && (previous.real_time_protection_enabled
                        != status.real_time_protection_enabled
                        || previous.antivirus_enabled != status.antivirus_enabled
                        || previous.running_mode != status.running_mode
                        || previous.tamper_protected != status.tamper_protected
                        || previous.signature_version != status.signature_version)
                {
                    let mut fact = Fact::new(
                        "defender_status_changed",
                        "defender",
                        "Microsoft Defender status",
                    );
                    fact.details.insert(
                        "previous_realtime".into(),
                        previous.real_time_protection_enabled.to_string(),
                    );
                    fact.details.insert(
                        "current_realtime".into(),
                        status.real_time_protection_enabled.to_string(),
                    );
                    fact.details
                        .insert("previous_mode".into(), previous.running_mode.clone());
                    fact.details
                        .insert("current_mode".into(), status.running_mode.clone());
                    self.emit(fact);
                }
                let _ = self.storage.save_latest_snapshot("defender", &status);
                let _ = self.storage.mark_health(
                    "defender",
                    if status.available {
                        HealthState::Healthy
                    } else {
                        HealthState::Degraded
                    },
                    status.error.as_deref(),
                    "Read-only Defender status via documented cmdlets.",
                );
            }
            Err(error) => {
                self.set_health_error("defender", &error, "Defender status is read-only.")
            }
        }
    }

    pub(crate) async fn system_cycle(self: &Arc<Self>) {
        match blocking(collect_system_status).await {
            Ok(status) => {
                self.sysmon_present
                    .store(status.sysmon_present, std::sync::atomic::Ordering::SeqCst);
                let _ = self.storage.save_latest_snapshot("system", &status);
                let _ = self.storage.mark_health(
                    "system",
                    HealthState::Healthy,
                    None,
                    if status.security_log_readable {
                        "Security log is readable."
                    } else {
                        "Security log requires elevation or Event Log Readers membership."
                    },
                );
            }
            Err(error) => self.set_health_error("system", &error, "System posture read-only."),
        }
        match blocking(collect_firewall).await {
            Ok(profiles) => {
                let previous: Option<Vec<FirewallProfile>> =
                    self.storage.get_latest_snapshot("firewall").ok().flatten();
                if let Some(previous) = previous {
                    let changed = previous.iter().any(|old| {
                        profiles
                            .iter()
                            .find(|new| new.name == old.name)
                            .map(|new| new.enabled != old.enabled)
                            .unwrap_or(false)
                    });
                    if changed {
                        let mut fact = Fact::new(
                            "firewall_profile_changed",
                            "firewall",
                            "Windows Firewall profile state",
                        );
                        fact.details.insert(
                            "profiles".into(),
                            profiles
                                .iter()
                                .map(|profile| format!("{}={}", profile.name, profile.enabled))
                                .collect::<Vec<_>>()
                                .join(","),
                        );
                        self.emit(fact);
                    }
                }
                let _ = self.storage.save_latest_snapshot("firewall", &profiles);
                let _ = self.storage.mark_health(
                    "firewall",
                    HealthState::Healthy,
                    None,
                    "Windows Firewall profile state is read-only.",
                );
            }
            Err(error) => self.set_health_error("firewall", &error, "Firewall state is read-only."),
        }
    }

    pub(crate) async fn report_cycle(self: &Arc<Self>) {
        match self.reports.ensure_due(&self.storage, now_utc()) {
            Ok(entries) => {
                let note = if entries.is_empty() {
                    "No report was due.".to_string()
                } else {
                    format!("{} report(s) generated locally.", entries.len())
                };
                let _ = self
                    .storage
                    .mark_health("reports", HealthState::Healthy, None, &note);
            }
            Err(error) => {
                let _ = self.storage.mark_health(
                    "reports",
                    HealthState::Error,
                    Some(&error.to_string()),
                    "Report generation failed; monitoring continues.",
                );
            }
        }
    }

    pub(crate) async fn retention_cycle(&self) {
        match self
            .storage
            .prune(self.settings.read().retention_days, "system")
        {
            Ok(summary) => {
                tracing::info!(?summary, "retention pass completed");
            }
            Err(error) => {
                self.set_health_error("storage", &error, "Retention failed; data was not deleted.");
            }
        }
    }

    /// Manual refresh triggered by the UI. Read-only and bounded.
    pub async fn refresh_now(self: &Arc<Self>) -> Result<crate::RefreshSummary> {
        self.process_cycle().await;
        self.network_cycle().await;
        self.services_cycle().await;
        self.persistence_cycle().await;
        self.defender_cycle().await;
        self.system_cycle().await;
        let event_records = self.refresh_event_logs().await?;
        let _ = self.reports.ensure_due(&self.storage, now_utc());
        Ok(crate::RefreshSummary {
            event_records,
            completed_at: now_utc(),
        })
    }
}
