#![forbid(unsafe_code)]
#![allow(unused_imports)]

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use sentinel_core::model::{
    AlertEvidence, Confidence, EventRecord, Fact, ScoreContribution, Severity, SignatureStatus,
};
use sentinel_core::risk::{cap_severity, clamp_score, severity_for_score};
use sentinel_core::time::now_utc;
use sentinel_core::util::{stable_key, truncate_chars};
use sentinel_core::{Result, SentinelError};
use serde::{Deserialize, Serialize};

mod evaluate;
mod loader;
mod model;
mod summaries;
mod toggle;

pub use model::*;
pub use summaries::*;
pub use toggle::*;

#[cfg(test)]
mod tests {
    use super::*;
    use sentinel_core::paths::PathScope;

    fn sample_rule() -> Rule {
        Rule {
            id: "SL-TEST".into(),
            name: "Test".into(),
            description: "Test rule".into(),
            severity: "medium".into(),
            confidence: "medium".into(),
            base_score: 30,
            enabled: true,
            version: 1,
            data_sources: vec!["process".into()],
            event_kinds: vec!["process_created".into()],
            false_positive_notes: "Portable apps".into(),
            recommended_investigation: vec!["Check signature".into()],
            mitre_attack: vec![],
            matcher: MatchSpec {
                path_scopes: vec!["temp".into(), "appdata".into()],
                signature_statuses: vec!["unsigned".into(), "unknown".into()],
                min_indicators: 2,
                ..Default::default()
            },
            correlation: None,
            source_path: String::new(),
        }
    }

    fn sample_fact() -> Fact {
        let mut fact = Fact::new(
            "process_created",
            "path:c:\\users\\a\\appdata\\local\\temp\\x.exe",
            "x.exe",
        );
        fact.path_scope = PathScope::Temp;
        fact.signature_status = SignatureStatus::Unsigned;
        fact.image_path = Some(r"C:\Users\a\AppData\Local\Temp\x.exe".into());
        fact
    }

    fn context() -> EvalContext {
        EvalContext {
            sysmon_present: false,
            trusted: false,
            history: vec![],
            account_event_count: 0,
        }
    }

    #[test]
    fn matches_user_writable_unsigned_process() {
        let set = RuleSet {
            rules: vec![sample_rule()],
            loaded_at: Utc::now(),
            content_hash: "x".into(),
        };
        let hits = set.evaluate(&sample_fact(), &context());
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].severity, Severity::Medium);
        assert!(hits[0].why_flagged.contains("user-writable"));
    }

    #[test]
    fn does_not_match_system_path() {
        let set = RuleSet {
            rules: vec![sample_rule()],
            loaded_at: Utc::now(),
            content_hash: "x".into(),
        };
        let mut fact = sample_fact();
        fact.path_scope = PathScope::Windows;
        assert!(set.evaluate(&fact, &context()).is_empty());
    }

    #[test]
    fn trust_suppresses_matching() {
        let set = RuleSet {
            rules: vec![sample_rule()],
            loaded_at: Utc::now(),
            content_hash: "x".into(),
        };
        let mut ctx = context();
        ctx.trusted = true;
        assert!(set.evaluate(&sample_fact(), &ctx).is_empty());
    }

    #[test]
    fn loads_the_shipped_rule_set() {
        let directory =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/detection-rules");
        let set = RuleSet::load_dir(&directory).expect("shipped rules should load");
        assert_eq!(set.rules.len(), 12);
        assert!(set.rules.iter().any(|rule| rule.id == "SL-0001"));
        assert!(set.rules.iter().any(|rule| rule.id == "SL-0012"));
        assert!(
            set.rules
                .iter()
                .all(|rule| rule.enabled && rule.version >= 1)
        );
    }

    #[test]
    fn toggles_only_the_top_level_enabled_value() {
        let path = std::env::temp_dir().join(format!(
            "sentinel-rule-toggle-{}-{}.toml",
            std::process::id(),
            now_utc().timestamp_nanos_opt().unwrap_or_default()
        ));
        let source = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../config/detection-rules/SL-0001-user-writable-process.toml"),
        )
        .expect("read rule")
        .replace("enabled = true", "enabled = true # keep this comment");
        std::fs::write(&path, source).expect("write temp rule");
        set_rule_enabled_file(&path, false).expect("disable rule");
        let updated = std::fs::read_to_string(&path).expect("read updated rule");
        let parsed: Rule = toml::from_str(&updated).expect("parse updated rule");
        assert!(!parsed.enabled);
        assert!(updated.contains("enabled = false # keep this comment"));
        assert!(updated.contains("false_positive_notes"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn sequence_requires_all_stages_in_order() {
        let rule = Rule {
            correlation: Some(Correlation {
                sequence: vec![
                    "process_created".into(),
                    "startup_created".into(),
                    "network_connected".into(),
                ],
                window_seconds: 600,
                group_by: "entity_key".into(),
                threshold: 0,
            }),
            matcher: MatchSpec::default(),
            event_kinds: vec!["network_connected".into()],
            ..sample_rule()
        };
        let set = RuleSet {
            rules: vec![rule],
            loaded_at: Utc::now(),
            content_hash: "x".into(),
        };
        let base = now_utc();
        let process = EventRecord {
            event_key: "e1".into(),
            timestamp: base - chrono::Duration::seconds(60),
            kind: "process_created".into(),
            entity_key: Some("path:c:\\x".into()),
            ..EventRecord::new("process_created", "test", "x")
        };
        let startup = EventRecord {
            event_key: "e2".into(),
            timestamp: base - chrono::Duration::seconds(30),
            kind: "startup_created".into(),
            entity_key: Some("path:c:\\x".into()),
            ..EventRecord::new("startup_created", "test", "x")
        };
        let mut fact = Fact::new("network_connected", "path:c:\\x", "x");
        fact.timestamp = base;
        let mut ctx = context();
        ctx.history = vec![process, startup];
        let hits = set.evaluate(&fact, &ctx);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].evidence.len(), 3);
    }

    #[test]
    fn rejects_a_rule_without_a_top_level_enabled_value() {
        let path = std::env::temp_dir().join(format!(
            "sentinel-rule-missing-enabled-{}-{}.toml",
            std::process::id(),
            now_utc().timestamp_nanos_opt().unwrap_or_default()
        ));
        let source = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../config/detection-rules/SL-0001-user-writable-process.toml"),
        )
        .expect("read rule");
        let without = source
            .lines()
            .filter(|line| !line.trim_start().starts_with("enabled ="))
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(&path, without).expect("write temp rule");
        let error = set_rule_enabled_file(&path, false).expect_err("must reject");
        assert!(matches!(error, SentinelError::Validation(_)));
        let _ = std::fs::remove_file(path);
    }
}
