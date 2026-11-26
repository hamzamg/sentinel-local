use super::*;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenderThreat {
    pub name: String,
    pub severity_id: Option<i64>,
    pub is_active: bool,
    pub did_execute: bool,
    pub last_detection: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenderStatus {
    pub available: bool,
    pub running_mode: String,
    pub antivirus_enabled: bool,
    pub real_time_protection_enabled: bool,
    pub behavior_monitoring_enabled: bool,
    pub tamper_protected: bool,
    pub signature_version: String,
    pub signature_age_days: i64,
    pub quick_scan_age_days: i64,
    pub last_quick_scan: Option<DateTime<Utc>>,
    pub last_full_scan: Option<DateTime<Utc>>,
    pub cloud_block_level: i64,
    pub maps_reporting: i64,
    pub pua_protection: i64,
    pub controlled_folder_access: i64,
    pub asr_rule_count: i64,
    pub exclusion_path_count: i64,
    pub exclusion_extension_count: i64,
    pub exclusion_process_count: i64,
    pub threats: Vec<DefenderThreat>,
    pub detections_count: i64,
    pub collected_at: DateTime<Utc>,
    pub error: Option<String>,
}
