use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInfo {
    pub name: String,
    pub display_name: String,
    pub state: String,
    pub start_mode: String,
    pub account: String,
    pub image_path: Option<String>,
    /// Redacted command line / image path arguments.
    pub command_line: Option<String>,
    pub signature: SignatureInfo,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub is_new: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledTaskInfo {
    pub task_key: String,
    pub task_path: String,
    pub task_name: String,
    pub state: String,
    pub author: Option<String>,
    pub principal: Option<String>,
    pub run_level: Option<String>,
    pub action_paths: Vec<String>,
    /// Redacted command line summaries; arguments are never shown raw.
    pub action_summaries: Vec<String>,
    pub triggers: Vec<String>,
    pub last_run: Option<DateTime<Utc>>,
    pub next_run: Option<DateTime<Utc>>,
    pub last_result: Option<i64>,
    pub signature: SignatureInfo,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub is_new: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupEntry {
    pub entry_key: String,
    pub name: String,
    pub location: String,
    pub source: String,
    pub target_path: Option<String>,
    pub command_line: Option<String>,
    pub signature: SignatureInfo,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub is_new: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriverInfo {
    pub name: String,
    pub display_name: String,
    pub state: String,
    pub start_mode: String,
    pub image_path: Option<String>,
    pub signature: SignatureInfo,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub is_new: bool,
}
