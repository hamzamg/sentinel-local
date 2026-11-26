use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    /// Stable identity: process GUID (Sysmon) or boot id + pid + creation time.
    pub identity: String,
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub name: String,
    pub image_path: Option<String>,
    pub user: Option<String>,
    pub session_id: Option<u32>,
    pub creation_time: Option<DateTime<Utc>>,
    /// Redacted before it reaches storage or the UI.
    pub command_line: Option<String>,
    pub signature: SignatureInfo,
    pub sha256: Option<String>,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub path_scope: PathScope,
    pub is_new: bool,
}
