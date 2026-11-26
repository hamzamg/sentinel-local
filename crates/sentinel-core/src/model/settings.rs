use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub monitoring_enabled: bool,
    pub notifications_enabled: bool,
    pub notification_min_severity: Severity,
    pub retention_days: u32,
    pub process_interval_seconds: u64,
    pub network_interval_seconds: u64,
    pub service_interval_seconds: u64,
    pub persistence_interval_seconds: u64,
    pub defender_interval_seconds: u64,
    pub event_poll_seconds: u64,
    pub reports_enabled: bool,
    pub launch_at_login: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            monitoring_enabled: true,
            notifications_enabled: true,
            notification_min_severity: Severity::High,
            retention_days: crate::DEFAULT_RETENTION_DAYS,
            process_interval_seconds: 7,
            network_interval_seconds: 7,
            service_interval_seconds: 60,
            persistence_interval_seconds: 300,
            defender_interval_seconds: 60,
            event_poll_seconds: 3,
            reports_enabled: true,
            launch_at_login: false,
        }
    }
}

impl AppSettings {
    /// Clamp values from the UI into safe bounded intervals.
    pub fn validated(mut self) -> Self {
        self.retention_days = self.retention_days.clamp(1, 365);
        self.process_interval_seconds = self.process_interval_seconds.clamp(5, 300);
        self.network_interval_seconds = self.network_interval_seconds.clamp(5, 300);
        self.service_interval_seconds = self.service_interval_seconds.clamp(30, 3_600);
        self.persistence_interval_seconds = self.persistence_interval_seconds.clamp(60, 3_600);
        self.defender_interval_seconds = self.defender_interval_seconds.clamp(30, 3_600);
        self.event_poll_seconds = self.event_poll_seconds.clamp(2, 60);
        self
    }
}
