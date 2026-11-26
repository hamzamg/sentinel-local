use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub monitoring_enabled: bool,
    pub collected_at: DateTime<Utc>,
    pub system: Option<SystemStatus>,
    pub defender: Option<DefenderStatus>,
    pub firewalls: Vec<FirewallProfile>,
    pub health: Vec<SourceHealth>,
    pub process_count: i64,
    pub connection_count: i64,
    pub listening_count: i64,
    pub service_count: i64,
    pub startup_count: i64,
    pub task_count: i64,
    pub driver_count: i64,
    pub new_services: i64,
    pub new_startup_entries: i64,
    pub new_tasks: i64,
    pub new_drivers: i64,
    pub alerts: SeverityCounts,
    pub baseline: Option<BaselineSummary>,
    pub recent_events: Vec<EventRecord>,
    pub sysmon_present: bool,
    pub event_gap_count: i64,
    pub dropped_events: i64,
}
