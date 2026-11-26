use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaselineSummary {
    pub id: i64,
    pub version: i64,
    pub label: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub item_count: i64,
    pub unreviewed_count: i64,
    pub trusted_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaselineItem {
    pub id: i64,
    pub baseline_id: i64,
    pub item_type: String,
    pub item_key: String,
    pub display_name: String,
    pub details: serde_json::Value,
    pub state: String,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustedItem {
    pub id: i64,
    pub item_type: String,
    pub item_key: String,
    pub reason: String,
    pub trusted_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}
