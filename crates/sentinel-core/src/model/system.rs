use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirewallProfile {
    pub name: String,
    pub enabled: bool,
    pub default_inbound_action: String,
    pub default_outbound_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStatus {
    pub os_name: String,
    pub display_version: String,
    pub build: String,
    pub architecture: String,
    pub uptime_seconds: i64,
    pub user: String,
    pub is_admin: bool,
    pub secure_boot: Option<bool>,
    pub uac_enabled: Option<bool>,
    pub sysmon_present: bool,
    pub security_log_readable: bool,
    pub timezone: String,
    pub collected_at: DateTime<Utc>,
}
