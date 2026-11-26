use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertStatus {
    New,
    Acknowledged,
    Investigating,
    Resolved,
    FalsePositive,
}

impl AlertStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Acknowledged => "acknowledged",
            Self::Investigating => "investigating",
            Self::Resolved => "resolved",
            Self::FalsePositive => "false_positive",
        }
    }

    pub fn from_str_lossy(value: &str) -> Option<Self> {
        match value {
            "new" => Some(Self::New),
            "acknowledged" => Some(Self::Acknowledged),
            "investigating" => Some(Self::Investigating),
            "resolved" => Some(Self::Resolved),
            "false_positive" => Some(Self::FalsePositive),
            _ => None,
        }
    }

    pub fn is_open(self) -> bool {
        matches!(self, Self::New | Self::Acknowledged | Self::Investigating)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreContribution {
    pub label: String,
    pub points: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertEvidence {
    pub evidence_key: String,
    pub kind: String,
    pub summary: String,
    pub observed_at: DateTime<Utc>,
    pub ref_id: Option<String>,
    pub details: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub id: i64,
    pub dedup_key: String,
    pub rule_id: String,
    pub rule_version: i64,
    pub rule_name: String,
    pub title: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub score: u8,
    pub status: AlertStatus,
    pub summary: String,
    pub why_flagged: String,
    pub false_positive_notes: String,
    pub investigation_steps: Vec<String>,
    pub mitre_attack: Vec<String>,
    pub entity_key: Option<String>,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub evidence_count: i64,
    pub notes: String,
    pub score_contributions: Vec<ScoreContribution>,
    pub evidence: Vec<AlertEvidence>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Alert payload produced by the rule engine before storage assigns an ID.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertDraft {
    pub dedup_key: String,
    pub rule_id: String,
    pub rule_version: i64,
    pub rule_name: String,
    pub title: String,
    pub severity: Severity,
    pub confidence: Confidence,
    pub score: u8,
    pub summary: String,
    pub why_flagged: String,
    pub false_positive_notes: String,
    pub investigation_steps: Vec<String>,
    pub mitre_attack: Vec<String>,
    pub entity_key: Option<String>,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
    pub score_contributions: Vec<ScoreContribution>,
    pub evidence: Vec<AlertEvidence>,
}
