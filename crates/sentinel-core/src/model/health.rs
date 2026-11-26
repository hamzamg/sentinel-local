use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceHealth {
    pub source: String,
    pub state: HealthState,
    pub last_attempt: Option<DateTime<Utc>>,
    pub last_success: Option<DateTime<Utc>>,
    pub last_error: Option<String>,
    pub consecutive_failures: u32,
    pub coverage_note: String,
    pub dropped_events: u64,
}

impl SourceHealth {
    pub fn starting(source: &str, coverage_note: impl Into<String>) -> Self {
        Self {
            source: source.to_string(),
            state: HealthState::Starting,
            last_attempt: None,
            last_success: None,
            last_error: None,
            consecutive_failures: 0,
            coverage_note: coverage_note.into(),
            dropped_events: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeverityCounts {
    pub informational: i64,
    pub low: i64,
    pub medium: i64,
    pub high: i64,
    pub critical: i64,
}

impl SeverityCounts {
    pub fn total(&self) -> i64 {
        self.informational + self.low + self.medium + self.high + self.critical
    }

    pub fn add(&mut self, severity: Severity) {
        match severity {
            Severity::Informational => self.informational += 1,
            Severity::Low => self.low += 1,
            Severity::Medium => self.medium += 1,
            Severity::High => self.high += 1,
            Severity::Critical => self.critical += 1,
        }
    }
}
