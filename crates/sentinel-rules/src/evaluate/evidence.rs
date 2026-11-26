use sentinel_core::model::{AlertEvidence, EventRecord, Fact};
use sentinel_core::util::{stable_key, truncate_chars};

pub(crate) fn build_evidence(fact: &Fact, sequence: &[EventRecord]) -> Vec<AlertEvidence> {
    let mut evidence = Vec::new();
    let evidence_key = stable_key(&[
        "fact",
        &fact.kind,
        &fact.entity_key,
        &fact.timestamp.timestamp_millis().to_string(),
    ]);
    let details = serde_json::json!({
        "indicator": fact.display_name,
        "path": fact.image_path,
        "signature": fact.signature_status.as_str(),
        "pathScope": fact.path_scope.as_str(),
        "remoteAddress": fact.remote_address,
        "remotePort": fact.remote_port,
        "user": fact.user,
        "account": fact.account,
        "details": fact.details,
    });
    evidence.push(AlertEvidence {
        evidence_key: evidence_key.clone(),
        kind: fact.kind.clone(),
        summary: truncate_chars(&fact.display_name, 300),
        observed_at: fact.timestamp,
        ref_id: Some(evidence_key),
        details,
    });
    for event in sequence {
        evidence.push(AlertEvidence {
            evidence_key: event.event_key.clone(),
            kind: event.kind.clone(),
            summary: truncate_chars(&event.summary, 300),
            observed_at: event.timestamp,
            ref_id: Some(event.event_key.clone()),
            details: serde_json::json!({
                "channel": event.channel,
                "provider": event.provider,
                "eventId": event.event_id,
                "fields": event.fields,
            }),
        });
    }
    evidence.sort_by_key(|item| item.observed_at);
    evidence
}
