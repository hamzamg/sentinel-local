#![forbid(unsafe_code)]

//! Alert construction and lifecycle policy.
//!
//! Persistence and deduplication live in `sentinel-storage`; this crate turns a
//! rule hit into a safe alert draft and validates user status transitions.

use sentinel_core::model::{AlertDraft, AlertStatus, Confidence, Severity};
use sentinel_core::{Result, SentinelError};
use sentinel_rules::RuleHit;

pub fn draft_from_hit(hit: &RuleHit) -> AlertDraft {
    AlertDraft {
        dedup_key: hit.dedup_key.clone(),
        rule_id: hit.rule_id.clone(),
        rule_version: hit.rule_version,
        rule_name: hit.rule_name.clone(),
        title: hit.title.clone(),
        severity: hit.severity,
        confidence: hit.confidence,
        score: hit.score,
        summary: hit.summary.clone(),
        why_flagged: hit.why_flagged.clone(),
        false_positive_notes: hit.false_positive_notes.clone(),
        investigation_steps: hit.investigation_steps.clone(),
        mitre_attack: hit.mitre_attack.clone(),
        entity_key: Some(hit.entity_key.clone()),
        first_seen: hit
            .evidence
            .iter()
            .map(|item| item.observed_at)
            .min()
            .unwrap_or_else(sentinel_core::time::now_utc),
        last_seen: hit
            .evidence
            .iter()
            .map(|item| item.observed_at)
            .max()
            .unwrap_or_else(sentinel_core::time::now_utc),
        score_contributions: hit.contributions.clone(),
        evidence: hit.evidence.clone(),
    }
}

/// Notification text never includes a command line, path or account. The
/// notification opens the app; the user reviews details inside it.
pub fn notification_body(hit: &RuleHit) -> String {
    format!(
        "{} · {} confidence · open Sentinel Local to review the evidence.",
        hit.title,
        hit.confidence.as_str()
    )
}

pub fn should_notify(severity: Severity, threshold: Severity) -> bool {
    severity.rank() >= threshold.rank()
}

pub fn allowed_transition(from: AlertStatus, to: AlertStatus) -> bool {
    match from {
        AlertStatus::New => matches!(
            to,
            AlertStatus::Acknowledged
                | AlertStatus::Investigating
                | AlertStatus::Resolved
                | AlertStatus::FalsePositive
        ),
        AlertStatus::Acknowledged => matches!(
            to,
            AlertStatus::Investigating
                | AlertStatus::Resolved
                | AlertStatus::FalsePositive
                | AlertStatus::New
        ),
        AlertStatus::Investigating => matches!(
            to,
            AlertStatus::Resolved | AlertStatus::FalsePositive | AlertStatus::Acknowledged
        ),
        AlertStatus::Resolved => {
            matches!(to, AlertStatus::Investigating | AlertStatus::FalsePositive)
        }
        AlertStatus::FalsePositive => {
            matches!(to, AlertStatus::Investigating | AlertStatus::Resolved)
        }
    }
}

pub fn validate_transition(from: AlertStatus, to: AlertStatus) -> Result<()> {
    if allowed_transition(from, to) {
        Ok(())
    } else {
        Err(SentinelError::Validation(format!(
            "status transition {} -> {} is not allowed",
            from.as_str(),
            to.as_str()
        )))
    }
}

pub fn confidence_label(value: Confidence) -> &'static str {
    match value {
        Confidence::Low => "Low confidence",
        Confidence::Medium => "Medium confidence",
        Confidence::High => "High confidence",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentinel_core::model::{AlertEvidence, ScoreContribution};
    use sentinel_core::time::now_utc;

    fn hit() -> RuleHit {
        RuleHit {
            rule_id: "SL-TEST".into(),
            rule_version: 1,
            rule_name: "Test".into(),
            title: "Test alert".into(),
            severity: Severity::High,
            confidence: Confidence::Medium,
            score: 65,
            summary: "summary".into(),
            why_flagged: "because".into(),
            false_positive_notes: "notes".into(),
            investigation_steps: vec!["step".into()],
            mitre_attack: vec![],
            entity_key: "path:x".into(),
            dedup_key: "dedup".into(),
            contributions: vec![ScoreContribution {
                label: "base".into(),
                points: 30,
            }],
            evidence: vec![AlertEvidence {
                evidence_key: "e".into(),
                kind: "process_created".into(),
                summary: "evidence".into(),
                observed_at: now_utc(),
                ref_id: None,
                details: serde_json::json!({}),
            }],
        }
    }

    #[test]
    fn converts_hit_to_draft() {
        let draft = draft_from_hit(&hit());
        assert_eq!(draft.rule_id, "SL-TEST");
        assert_eq!(draft.evidence.len(), 1);
        assert_eq!(draft.score, 65);
    }

    #[test]
    fn validates_status_transitions() {
        assert!(validate_transition(AlertStatus::New, AlertStatus::Investigating).is_ok());
        assert!(validate_transition(AlertStatus::New, AlertStatus::FalsePositive).is_ok());
        assert!(validate_transition(AlertStatus::FalsePositive, AlertStatus::New).is_err());
    }

    #[test]
    fn notification_threshold_works() {
        assert!(should_notify(Severity::High, Severity::High));
        assert!(should_notify(Severity::Critical, Severity::High));
        assert!(!should_notify(Severity::Medium, Severity::High));
    }
}
