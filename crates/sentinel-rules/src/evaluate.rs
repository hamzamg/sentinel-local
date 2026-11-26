use super::*;

pub(crate) fn evaluate_rule(rule: &Rule, fact: &Fact, context: &EvalContext) -> Option<RuleHit> {
    if !rule.event_kinds.iter().any(|kind| kind == &fact.kind) {
        return None;
    }
    let spec = &rule.matcher;
    let name = fact.display_name.to_ascii_lowercase();
    if !spec.names.is_empty()
        && !spec
            .names
            .iter()
            .any(|candidate| name_matches(&name, &candidate.to_ascii_lowercase()))
    {
        return None;
    }
    if spec
        .exclude_names
        .iter()
        .any(|candidate| name_matches(&name, &candidate.to_ascii_lowercase()))
    {
        return None;
    }
    if !spec.path_scopes.is_empty()
        && !spec
            .path_scopes
            .iter()
            .any(|scope| scope == fact.path_scope.as_str())
    {
        return None;
    }
    if spec.exclude_system_paths && fact.path_scope.is_system_location() {
        return None;
    }
    if !spec.signature_statuses.is_empty()
        && !spec
            .signature_statuses
            .iter()
            .any(|status| status == fact.signature_status.as_str())
    {
        return None;
    }
    if spec.require_external {
        let remote = fact.remote_address.as_deref()?;
        if !sentinel_core::paths::is_external_address(remote) {
            return None;
        }
    }
    if spec.require_repeated {
        let count = fact
            .details
            .get("session_count")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        if count < spec.min_session_count.max(2) {
            return None;
        }
    }
    if spec.new_since_baseline
        && fact
            .details
            .get("baseline_new")
            .map(String::as_str)
            .unwrap_or("false")
            != "true"
    {
        return None;
    }
    if !spec.accounts.is_empty() {
        let account = format!(
            "{} {}",
            fact.account.as_deref().unwrap_or(""),
            fact.user.as_deref().unwrap_or("")
        )
        .to_ascii_lowercase();
        if !spec
            .accounts
            .iter()
            .any(|candidate| account.contains(&candidate.to_ascii_lowercase()))
        {
            return None;
        }
    }
    if !spec.event_ids.is_empty() {
        let event_id = fact
            .details
            .get("event_id")
            .and_then(|value| value.parse::<u32>().ok());
        if !event_id
            .map(|value| spec.event_ids.contains(&value))
            .unwrap_or(false)
        {
            return None;
        }
    }
    let command_line = fact
        .command_line
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();
    if !spec.command_line_contains.is_empty()
        && !spec
            .command_line_contains
            .iter()
            .any(|needle| command_line.contains(&needle.to_ascii_lowercase()))
    {
        return None;
    }

    let mut indicators = Vec::new();
    if fact.path_scope.is_user_writable() {
        indicators.push("user-writable path".to_string());
    }
    match fact.signature_status {
        SignatureStatus::Unsigned => indicators.push("unsigned binary".to_string()),
        SignatureStatus::Invalid => indicators.push("invalid signature".to_string()),
        SignatureStatus::Unknown => indicators.push("signature unavailable".to_string()),
        SignatureStatus::Valid => {}
    }
    if fact
        .remote_address
        .as_deref()
        .map(sentinel_core::paths::is_external_address)
        .unwrap_or(false)
    {
        indicators.push("external destination".to_string());
    }
    if spec.require_repeated
        || fact
            .details
            .get("session_count")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0)
            >= spec.min_session_count.max(2)
    {
        indicators.push("repeated connection".to_string());
    }
    let account_lower = fact.account.as_deref().unwrap_or("").to_ascii_lowercase();
    if account_lower.contains("system")
        || account_lower.contains("local service")
        || account_lower.contains("network service")
    {
        indicators.push("sensitive service account".to_string());
    }
    let mut command_indicators = 0usize;
    for needle in &spec.command_line_indicators {
        if command_line.contains(&needle.to_ascii_lowercase()) {
            command_indicators += 1;
            indicators.push(format!("command-line indicator: {needle}"));
        }
    }
    if spec.command_line_min > 0 && command_indicators < spec.command_line_min {
        return None;
    }
    if spec.min_indicators > 0 && indicators.len() < spec.min_indicators {
        return None;
    }

    let mut sequence_events = Vec::new();
    if let Some(correlation) = &rule.correlation {
        if !correlation.sequence.is_empty() {
            let matched = match_sequence(rule, fact, context, correlation)?;
            sequence_events = matched;
        }
        if correlation.threshold > 0 {
            let observed = context.account_event_count + 1;
            if (observed as u32) < correlation.threshold {
                return None;
            }
            indicators.push(format!(
                "{} events for the same account in the window",
                observed
            ));
        }
    }

    let mut contributions = vec![ScoreContribution {
        label: format!("{} base score", rule.id),
        points: rule.base_score,
    }];
    if fact.path_scope.is_user_writable() {
        contributions.push(ScoreContribution {
            label: "user-writable path".into(),
            points: 8,
        });
    }
    match fact.signature_status {
        SignatureStatus::Unsigned | SignatureStatus::Invalid => {
            contributions.push(ScoreContribution {
                label: "unsigned or invalid signature".into(),
                points: 10,
            })
        }
        SignatureStatus::Unknown => contributions.push(ScoreContribution {
            label: "signature unavailable".into(),
            points: 4,
        }),
        SignatureStatus::Valid => {}
    }
    if fact
        .remote_address
        .as_deref()
        .map(sentinel_core::paths::is_external_address)
        .unwrap_or(false)
    {
        contributions.push(ScoreContribution {
            label: "external destination".into(),
            points: 6,
        });
    }
    if indicators
        .iter()
        .any(|indicator| indicator == "repeated connection")
    {
        contributions.push(ScoreContribution {
            label: "repeat behavior".into(),
            points: 5,
        });
    }
    if indicators
        .iter()
        .any(|indicator| indicator == "sensitive service account")
    {
        contributions.push(ScoreContribution {
            label: "sensitive service account".into(),
            points: 12,
        });
    }
    if !sequence_events.is_empty() {
        contributions.push(ScoreContribution {
            label: "correlated sequence".into(),
            points: 10,
        });
    }
    if fact
        .details
        .get("baseline_new")
        .map(String::as_str)
        .unwrap_or("false")
        == "true"
    {
        contributions.push(ScoreContribution {
            label: "new since baseline".into(),
            points: 3,
        });
    }
    let score = clamp_score(contributions.iter().map(|item| item.points).sum());
    let declared = Severity::from_str_lossy(&rule.severity);
    let calculated = severity_for_score(score.max(0) as u8);
    let severity = cap_severity(calculated, declared);
    let base_confidence = Confidence::from_str_lossy(&rule.confidence);
    let snapshot_dependent = !context.sysmon_present
        && rule
            .data_sources
            .iter()
            .any(|source| source == "process" || source == "network");
    let confidence = sentinel_core::risk::adjusted_confidence(
        base_confidence,
        snapshot_dependent,
        context.sysmon_present,
    );

    let evidence = build_evidence(fact, &sequence_events);
    let dedup_context = fact
        .remote_address
        .as_deref()
        .map(|value| format!("{}:{}", value, fact.remote_port.unwrap_or(0)))
        .or_else(|| fact.account.clone())
        .unwrap_or_else(|| fact.entity_key.clone());
    let dedup_key = format!("{}:{}:{}", rule.id, fact.entity_key, dedup_context);
    let why = format!(
        "{} Matched: {}. This is an observed pattern, not proof of compromise.",
        rule.description,
        if indicators.is_empty() {
            "rule conditions".to_string()
        } else {
            indicators.join(", ")
        }
    );
    Some(RuleHit {
        rule_id: rule.id.clone(),
        rule_version: rule.version,
        rule_name: rule.name.clone(),
        title: rule.name.clone(),
        severity,
        confidence,
        score: score.max(0) as u8,
        summary: truncate_chars(
            &format!("{} — {}", fact.display_name, rule.description),
            500,
        ),
        why_flagged: why,
        false_positive_notes: rule.false_positive_notes.clone(),
        investigation_steps: rule.recommended_investigation.clone(),
        mitre_attack: rule.mitre_attack.clone(),
        entity_key: fact.entity_key.clone(),
        dedup_key,
        contributions,
        evidence,
    })
}

fn match_sequence(
    rule: &Rule,
    fact: &Fact,
    context: &EvalContext,
    correlation: &Correlation,
) -> Option<Vec<EventRecord>> {
    let window = chrono::Duration::seconds(correlation.window_seconds as i64);
    let cutoff = fact.timestamp - window;
    let mut timeline: Vec<EventRecord> = context
        .history
        .iter()
        .filter(|event| {
            event.timestamp >= cutoff
                && event.timestamp <= fact.timestamp
                && event.entity_key.as_deref() == Some(fact.entity_key.as_str())
        })
        .cloned()
        .collect();
    timeline.sort_by_key(|event| event.timestamp);

    let mut used = HashSet::new();
    let mut selected = Vec::new();
    let mut cursor = cutoff;
    for stage in &correlation.sequence {
        let alternatives: Vec<&str> = stage.split('|').collect();
        let found = timeline.iter().position(|event| {
            event.timestamp >= cursor
                && event.timestamp <= fact.timestamp
                && alternatives.iter().any(|kind| *kind == event.kind)
                && !used.contains(&event.event_key)
        });
        match found {
            Some(index) => {
                let event = &timeline[index];
                cursor = event.timestamp;
                used.insert(event.event_key.clone());
                selected.push(event.clone());
            }
            None => {
                // The current fact may be the final stage even if the collector
                // has not persisted it yet.
                if correlation
                    .sequence
                    .last()
                    .map(|last| last.split('|').any(|kind| kind == fact.kind))
                    .unwrap_or(false)
                    && selected.len() + 1 == correlation.sequence.len()
                {
                    break;
                }
                return None;
            }
        }
    }
    // Verify the fact itself satisfies the final stage.
    let final_stage = correlation.sequence.last()?;
    if !final_stage.split('|').any(|kind| kind == fact.kind) {
        return None;
    }
    let _ = rule;
    Some(selected)
}

mod evidence;

use evidence::build_evidence;

fn name_matches(actual: &str, candidate: &str) -> bool {
    if let Some(prefix) = candidate.strip_suffix('*') {
        actual.starts_with(prefix)
    } else if let Some(suffix) = candidate.strip_prefix('*') {
        actual.ends_with(suffix)
    } else {
        actual == candidate
    }
}
