use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub severity: String,
    pub confidence: String,
    pub base_score: i32,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub version: i64,
    #[serde(default)]
    pub data_sources: Vec<String>,
    #[serde(default)]
    pub event_kinds: Vec<String>,
    #[serde(default)]
    pub false_positive_notes: String,
    #[serde(default)]
    pub recommended_investigation: Vec<String>,
    #[serde(default)]
    pub mitre_attack: Vec<String>,
    #[serde(default, rename = "match")]
    pub matcher: MatchSpec,
    #[serde(default)]
    pub correlation: Option<Correlation>,
    /// Absolute path of the TOML file that supplied this rule. Never accepted
    /// from the WebView; populated by `load_dir`.
    #[serde(skip)]
    pub source_path: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MatchSpec {
    #[serde(default)]
    pub path_scopes: Vec<String>,
    #[serde(default)]
    pub signature_statuses: Vec<String>,
    #[serde(default)]
    pub names: Vec<String>,
    #[serde(default)]
    pub exclude_names: Vec<String>,
    #[serde(default)]
    pub accounts: Vec<String>,
    #[serde(default)]
    pub command_line_contains: Vec<String>,
    #[serde(default)]
    pub command_line_indicators: Vec<String>,
    #[serde(default)]
    pub command_line_min: usize,
    #[serde(default)]
    pub event_ids: Vec<u32>,
    #[serde(default)]
    pub exclude_system_paths: bool,
    #[serde(default)]
    pub require_external: bool,
    #[serde(default)]
    pub require_repeated: bool,
    #[serde(default)]
    pub min_session_count: u32,
    #[serde(default)]
    pub new_since_baseline: bool,
    #[serde(default)]
    pub min_indicators: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Correlation {
    #[serde(default)]
    pub sequence: Vec<String>,
    #[serde(default)]
    pub window_seconds: u64,
    #[serde(default = "default_group")]
    pub group_by: String,
    #[serde(default)]
    pub threshold: u32,
}

fn default_group() -> String {
    "entity_key".to_string()
}

#[derive(Debug, Clone)]
pub struct RuleSet {
    pub rules: Vec<Rule>,
    pub loaded_at: DateTime<Utc>,
    pub content_hash: String,
}

#[derive(Debug, Clone, Default)]
pub struct EvalContext {
    pub sysmon_present: bool,
    pub trusted: bool,
    /// Prior events for the same entity key, within the largest correlation window.
    pub history: Vec<EventRecord>,
    /// Prior events for the same account in the logon window.
    pub account_event_count: i64,
}

#[derive(Debug, Clone)]
pub struct RuleHit {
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
    pub entity_key: String,
    pub dedup_key: String,
    pub contributions: Vec<ScoreContribution>,
    pub evidence: Vec<AlertEvidence>,
}
