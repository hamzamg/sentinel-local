use crate::model::{Confidence, Severity};

/// Map a 0–100 score to a severity band. This is a starting policy, not a claim
/// of certainty. Rules declare a cap and confidence separately.
pub fn severity_for_score(score: u8) -> Severity {
    match score {
        0..=19 => Severity::Informational,
        20..=39 => Severity::Low,
        40..=59 => Severity::Medium,
        60..=79 => Severity::High,
        _ => Severity::Critical,
    }
}

pub fn clamp_score(score: i32) -> i32 {
    score.clamp(0, 100)
}

/// A single rule can never exceed its declared severity.
pub fn cap_severity(calculated: Severity, declared: Severity) -> Severity {
    Severity::from_rank(calculated.rank().min(declared.rank()))
}

/// Confidence is lowered when a data source is missing or snapshot-only.
pub fn adjusted_confidence(
    base: Confidence,
    snapshot_only: bool,
    sysmon_present: bool,
) -> Confidence {
    if !snapshot_only {
        return base;
    }
    match (base, sysmon_present) {
        (Confidence::High, false) => Confidence::Medium,
        (Confidence::Medium, false) => Confidence::Low,
        (other, _) => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_bands_are_stable() {
        assert_eq!(severity_for_score(0), Severity::Informational);
        assert_eq!(severity_for_score(19), Severity::Informational);
        assert_eq!(severity_for_score(20), Severity::Low);
        assert_eq!(severity_for_score(40), Severity::Medium);
        assert_eq!(severity_for_score(60), Severity::High);
        assert_eq!(severity_for_score(100), Severity::Critical);
    }

    #[test]
    fn cap_prevents_single_indicator_critical() {
        assert_eq!(
            cap_severity(Severity::Critical, Severity::Medium),
            Severity::Medium
        );
        assert_eq!(cap_severity(Severity::Low, Severity::High), Severity::Low);
    }

    #[test]
    fn snapshot_only_lowers_confidence() {
        assert_eq!(
            adjusted_confidence(Confidence::High, true, false),
            Confidence::Medium
        );
        assert_eq!(
            adjusted_confidence(Confidence::Medium, true, false),
            Confidence::Low
        );
        assert_eq!(
            adjusted_confidence(Confidence::High, false, false),
            Confidence::High
        );
    }
}
