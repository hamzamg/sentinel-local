use super::*;

impl Collector {
    pub(crate) async fn initial_services(&self) {
        match blocking(collect_services).await {
            Ok(items) => {
                if let Err(error) = self.storage.sync_services(&items, false) {
                    self.storage
                        .mark_health(
                            "services",
                            HealthState::Error,
                            Some(&error.to_string()),
                            COVERAGE_PERSISTENCE,
                        )
                        .ok();
                } else {
                    self.storage
                        .mark_health("services", HealthState::Healthy, None, COVERAGE_PERSISTENCE)
                        .ok();
                }
            }
            Err(error) => self.set_health_error("services", &error, COVERAGE_PERSISTENCE),
        }
    }

    pub(crate) async fn initial_persistence(&self) {
        match blocking(sentinel_windows::collect_tasks).await {
            Ok(items) => {
                if let Err(error) = self.storage.sync_tasks(&items, false) {
                    self.set_health_error("tasks", &error, COVERAGE_PERSISTENCE);
                } else {
                    let _ = self.storage.mark_health(
                        "tasks",
                        HealthState::Healthy,
                        None,
                        COVERAGE_PERSISTENCE,
                    );
                }
            }
            Err(error) => self.set_health_error("tasks", &error, COVERAGE_PERSISTENCE),
        }
        match blocking(collect_startup).await {
            Ok(items) => {
                if let Err(error) = self.storage.sync_startup(&items, false) {
                    self.set_health_error("startup", &error, COVERAGE_PERSISTENCE);
                } else {
                    let _ = self.storage.mark_health(
                        "startup",
                        HealthState::Healthy,
                        None,
                        COVERAGE_PERSISTENCE,
                    );
                }
            }
            Err(error) => self.set_health_error("startup", &error, COVERAGE_PERSISTENCE),
        }
        match blocking(collect_drivers).await {
            Ok(items) => {
                if let Err(error) = self.storage.sync_drivers(&items, false) {
                    self.set_health_error("drivers", &error, COVERAGE_PERSISTENCE);
                } else {
                    let _ = self.storage.mark_health(
                        "drivers",
                        HealthState::Healthy,
                        None,
                        COVERAGE_PERSISTENCE,
                    );
                }
            }
            Err(error) => self.set_health_error("drivers", &error, COVERAGE_PERSISTENCE),
        }
    }

    pub(crate) async fn initial_defender(&self) {
        match blocking(collect_defender).await {
            Ok(status) => {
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

    pub(crate) async fn initial_system(&self) {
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
    }

    pub(crate) async fn initial_firewall(&self) {
        match blocking(collect_firewall).await {
            Ok(profiles) => {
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
}
