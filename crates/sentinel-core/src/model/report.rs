use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportEntry {
    pub kind: String,
    pub period: String,
    pub path: String,
    pub title: String,
    pub generated_at: DateTime<Utc>,
    pub size_bytes: u64,
}
