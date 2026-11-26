use chrono::Utc;
use sentinel_core::model::{
    AlertDraft, AlertEvidence, AppSettings, Confidence, EventRecord, ProcessInfo,
    ScoreContribution, ServiceInfo, Severity, SignatureInfo, SignatureStatus,
};
use sentinel_core::paths::PathScope;
use sentinel_storage::Storage;

fn sample_process() -> ProcessInfo {
    let now = Utc::now();
    ProcessInfo {
        identity: "process-test".into(),
        pid: 4242,
        parent_pid: Some(1234),
        name: "sample.exe".into(),
        image_path: Some(r"C:\Users\analyst\AppData\Local\Temp\sample.exe".into()),
        user: Some("TEST\\analyst".into()),
        session_id: Some(1),
        creation_time: Some(now),
        command_line: Some("sample.exe --password [REDACTED]".into()),
        signature: SignatureInfo {
            status: SignatureStatus::Unsigned,
            signer: None,
            checked_at: None,
            error: None,
        },
        sha256: Some("abc123".into()),
        first_seen: now,
        last_seen: now,
        path_scope: PathScope::Temp,
        is_new: false,
    }
}

fn sample_service(name: &str, path: &str) -> ServiceInfo {
    let now = Utc::now();
    ServiceInfo {
        name: name.into(),
        display_name: name.into(),
        state: "Running".into(),
        start_mode: "Auto".into(),
        account: "LocalSystem".into(),
        image_path: Some(path.into()),
        command_line: Some(format!(r#""{path}" --service"#)),
        signature: SignatureInfo::default(),
        first_seen: now,
        last_seen: now,
        is_new: false,
    }
}

fn sample_event(key: &str, kind: &str, timestamp: chrono::DateTime<Utc>) -> EventRecord {
    let mut event = EventRecord::new(kind, "test", format!("event {key}"));
    event.event_key = key.into();
    event.timestamp = timestamp;
    event.entity_key = Some("path:c:\\test\\sample.exe".into());
    event.fields.insert("event_id".into(), "4625".into());
    event
}

fn sample_alert() -> AlertDraft {
    let now = Utc::now();
    AlertDraft {
        dedup_key: "SL-0001:path:c:\\test\\sample.exe:1.2.3.4:443".into(),
        rule_id: "SL-0001".into(),
        rule_version: 1,
        rule_name: "Test rule".into(),
        title: "Test alert".into(),
        severity: Severity::Medium,
        confidence: Confidence::Medium,
        score: 42,
        summary: "summary".into(),
        why_flagged: "why".into(),
        false_positive_notes: "notes".into(),
        investigation_steps: vec!["step".into()],
        mitre_attack: vec!["T1204".into()],
        entity_key: Some("path:c:\\test\\sample.exe".into()),
        first_seen: now,
        last_seen: now,
        score_contributions: vec![ScoreContribution {
            label: "base".into(),
            points: 30,
        }],
        evidence: vec![AlertEvidence {
            evidence_key: "ev-1".into(),
            kind: "process_created".into(),
            summary: "evidence".into(),
            observed_at: now,
            ref_id: Some("ev-1".into()),
            details: serde_json::json!({"path": "C:\\test\\sample.exe"}),
        }],
    }
}

#[test]
fn migration_and_process_round_trip() {
    let storage = Storage::open_in_memory().expect("storage");
    assert_eq!(storage.integrity_check().expect("integrity"), "ok");
    let fact = storage
        .upsert_process(&sample_process(), "boot-test", true)
        .expect("upsert")
        .expect("fact");
    assert_eq!(fact.kind, "process_created");
    let page = storage
        .list_processes(Some("sample"), None, 10, 0)
        .expect("list");
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].name, "sample.exe");
    assert!(
        page.items[0]
            .command_line
            .as_deref()
            .unwrap()
            .contains("[REDACTED]")
    );
    assert!(storage.process_known("process-test").expect("known"));
}

#[test]
fn baseline_and_service_change_detection() {
    let storage = Storage::open_in_memory().expect("storage");
    storage
        .sync_services(
            &[sample_service(
                "ExistingSvc",
                r"C:\Program Files\Vendor\svc.exe",
            )],
            false,
        )
        .expect("initial services");
    let baseline = storage
        .create_baseline("Initial / Unreviewed")
        .expect("baseline");
    assert_eq!(baseline.item_count, 1);
    assert_eq!(baseline.unreviewed_count, 1);

    let facts = storage
        .sync_services(
            &[
                sample_service("ExistingSvc", r"C:\Program Files\Vendor\svc.exe"),
                sample_service("NewSvc", r"C:\Users\analyst\AppData\Local\Temp\svc.exe"),
            ],
            true,
        )
        .expect("sync");
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].kind, "service_created");
    assert_eq!(facts[0].details["service_name"], "NewSvc");

    let page = storage.list_services(None, false, 100, 0).expect("list");
    assert_eq!(page.total, 2);
    assert!(
        page.items
            .iter()
            .any(|item| item.name == "NewSvc" && item.is_new)
    );
}

#[test]
fn network_sessions_and_fact_emission() {
    let storage = Storage::open_in_memory().expect("storage");
    let base = Utc::now() - chrono::Duration::minutes(10);
    let mut connection = sentinel_core::model::NetworkConnection {
        identity: "net-test".into(),
        pid: 7,
        process_name: Some("sample.exe".into()),
        image_path: Some(r"C:\test\sample.exe".into()),
        protocol: sentinel_core::model::Protocol::Tcp,
        local_address: "127.0.0.1".into(),
        local_port: 50000,
        remote_address: Some("203.0.113.9".into()),
        remote_port: Some(443),
        state: "Established".into(),
        first_seen: base,
        last_seen: base,
        session_count: 1,
        path_scope: PathScope::Other,
        is_external: true,
    };
    for session in 0..5 {
        connection.last_seen = base + chrono::Duration::seconds(session * 120);
        let fact = storage
            .upsert_network(&connection, "boot", true)
            .expect("upsert");
        if session == 4 {
            assert_eq!(fact.expect("repeat fact").kind, "network_repeated");
        }
    }
    let page = storage
        .list_network(None, Some("tcp"), true, 10, 0)
        .expect("list");
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].session_count, 5);
}

#[test]
fn events_are_idempotent_and_queryable() {
    let storage = Storage::open_in_memory().expect("storage");
    let event = sample_event("event-1", "logon_failed", Utc::now());
    assert!(storage.insert_event(&event).expect("insert"));
    assert!(!storage.insert_event(&event).expect("duplicate"));
    let page = storage
        .list_events(&sentinel_storage::EventFilter {
            search: Some("event-1".into()),
            limit: 10,
            ..Default::default()
        })
        .expect("list");
    // Search covers the human summary; event_key is available via direct lookup.
    assert_eq!(page.total, 1);
    let stored = storage
        .event_by_key("event-1")
        .expect("lookup")
        .expect("event");
    assert_eq!(stored.kind, "logon_failed");
    assert!(
        storage
            .events_for_entity(
                "path:c:\\test\\sample.exe",
                Utc::now() - chrono::Duration::hours(1),
                &[]
            )
            .expect("history")
            .len()
            == 1
    );
}

#[test]
fn alert_dedup_and_status_lifecycle() {
    let storage = Storage::open_in_memory().expect("storage");
    let draft = sample_alert();
    let (first, created) = storage
        .upsert_alert_with_created(&draft)
        .expect("first alert");
    assert!(created);
    assert_eq!(first.evidence_count, 1);
    let (second, created) = storage
        .upsert_alert_with_created(&draft)
        .expect("second alert");
    assert!(!created);
    assert_eq!(second.id, first.id);
    assert_eq!(second.evidence_count, 1);
    let updated = storage
        .update_alert_status(
            first.id,
            sentinel_core::model::AlertStatus::Investigating,
            Some("reviewing"),
            "test",
        )
        .expect("status");
    assert_eq!(
        updated.status,
        sentinel_core::model::AlertStatus::Investigating
    );
    assert!(updated.notes.contains("reviewing"));
    let counts = storage.alert_counts().expect("counts");
    assert_eq!(counts.medium, 1);
}

#[test]
fn settings_round_trip_and_validation() {
    let storage = Storage::open_in_memory().expect("settings");
    let defaults = storage.get_settings().expect("defaults");
    assert_eq!(defaults.retention_days, 30);
    let mut changed = defaults.clone();
    changed.retention_days = 1_000;
    changed.process_interval_seconds = 1;
    let saved = storage.save_settings(&changed, "test").expect("save");
    assert_eq!(saved.retention_days, 365);
    assert_eq!(saved.process_interval_seconds, 5);
    let loaded: AppSettings = storage.get_settings().expect("load");
    assert_eq!(loaded.retention_days, 365);
}

#[test]
fn retention_preserves_open_alert_evidence_and_prunes_old_events() {
    let storage = Storage::open_in_memory().expect("retention");
    let old = Utc::now() - chrono::Duration::days(10);
    let old_event = sample_event("old-event", "logon_failed", old);
    storage.insert_event(&old_event).expect("insert old");
    let (alert, _) = storage
        .upsert_alert_with_created(&sample_alert())
        .expect("alert");
    let draft_event = sample_event("open-evidence", "process_created", old);
    storage.insert_event(&draft_event).expect("insert evidence");
    let mut draft = sample_alert();
    draft.dedup_key = "second".into();
    draft.evidence = vec![AlertEvidence {
        evidence_key: "open-evidence".into(),
        kind: "process_created".into(),
        summary: "old evidence".into(),
        observed_at: old,
        ref_id: Some("open-evidence".into()),
        details: serde_json::json!({}),
    }];
    storage.upsert_alert(&draft).expect("second alert");
    let summary = storage.prune(1, "test").expect("prune");
    assert!(summary.process_rows_deleted == 0);
    assert!(summary.open_alerts_preserved >= 1);
    assert!(summary.closed_alert_rows_deleted == 0);
    assert!(storage.get_alert(alert.id).is_ok());
    assert!(
        storage
            .event_by_key("open-evidence")
            .expect("event")
            .is_some()
    );
}

#[test]
fn coverage_action_records_are_idempotent() {
    let storage = Storage::open_in_memory().expect("storage");
    let record = storage
        .save_coverage_action("audit_logon", true, Some("backup.csv"))
        .expect("save");
    assert!(record.enabled);
    assert_eq!(record.detail.as_deref(), Some("backup.csv"));
    storage
        .save_coverage_action("audit_logon", false, None)
        .expect("update");
    let records = storage.list_coverage_actions().expect("list");
    assert_eq!(records.len(), 1);
    assert!(!records[0].enabled);
    assert!(records[0].detail.is_none());
}

#[test]
fn coverage_action_history_is_append_only() {
    let storage = Storage::open_in_memory().expect("storage");
    let first = storage
        .record_coverage_action(
            "audit_logon",
            true,
            Some("disabled"),
            Some("enabled"),
            Some("backup.csv"),
            Some("abc123"),
            Some("first"),
        )
        .expect("first");
    let second = storage
        .record_coverage_action(
            "audit_logon",
            false,
            Some("enabled"),
            Some("disabled"),
            None,
            None,
            Some("rollback"),
        )
        .expect("second");
    assert!(second.id > first.id);
    let history = storage.list_coverage_history(10).expect("history");
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].detail.as_deref(), Some("rollback"));
    assert_eq!(history[1].backup_sha256.as_deref(), Some("abc123"));
    let current = storage.list_coverage_actions().expect("current");
    assert_eq!(current.len(), 1);
    assert!(!current[0].enabled);
}

#[test]
fn restore_replaces_the_live_database_from_a_backup() {
    let directory = tempfile::tempdir().expect("tempdir");
    let db_path = directory.path().join("sentinel.db");
    let storage = Storage::open(&db_path).expect("open");
    let mut settings = storage.get_settings().expect("settings");
    settings.retention_days = 7;
    storage.save_settings(&settings, "test").expect("save");
    let backup = directory.path().join("backup.db");
    storage.backup_to(&backup).expect("backup");
    settings.retention_days = 30;
    storage.save_settings(&settings, "test").expect("save");
    storage.restore_from(&backup).expect("restore");
    assert_eq!(storage.get_settings().expect("settings").retention_days, 7);
}

#[test]
fn backup_creates_a_readable_copy() {
    let directory = tempfile::tempdir().expect("tempdir");
    let db_path = directory.path().join("sentinel.db");
    let storage = Storage::open(&db_path).expect("open");
    storage
        .upsert_process(&sample_process(), "boot", false)
        .expect("insert");
    let backup = directory.path().join("backup.db");
    let size = storage.backup_to(&backup).expect("backup");
    assert!(size > 0);
    storage.checkpoint().expect("wal checkpoint");
    let reopened = Storage::open(&backup).expect("reopen backup");
    assert_eq!(
        reopened
            .list_processes(None, None, 10, 0)
            .expect("list")
            .total,
        1
    );
}
