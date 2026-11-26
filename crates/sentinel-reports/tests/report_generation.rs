use chrono::Utc;
use sentinel_core::model::{
    AlertDraft, AlertEvidence, Confidence, ProcessInfo, ScoreContribution, ServiceInfo, Severity,
    SignatureInfo,
};
use sentinel_core::paths::PathScope;
use sentinel_reports::ReportService;
use sentinel_storage::Storage;

fn process() -> ProcessInfo {
    let now = Utc::now();
    ProcessInfo {
        identity: "report-process".into(),
        pid: 12,
        parent_pid: None,
        name: "report-sample.exe".into(),
        image_path: Some(r"C:\Users\a\AppData\Local\Temp\report-sample.exe".into()),
        user: Some("TEST\\analyst".into()),
        session_id: Some(1),
        creation_time: Some(now),
        command_line: Some("report-sample.exe --password [REDACTED]".into()),
        signature: SignatureInfo::default(),
        sha256: None,
        first_seen: now,
        last_seen: now,
        path_scope: PathScope::Temp,
        is_new: true,
    }
}

fn service(name: &str, path: &str) -> ServiceInfo {
    let now = Utc::now();
    ServiceInfo {
        name: name.into(),
        display_name: name.into(),
        state: "Running".into(),
        start_mode: "Auto".into(),
        account: "LocalSystem".into(),
        image_path: Some(path.into()),
        command_line: None,
        signature: SignatureInfo::default(),
        first_seen: now,
        last_seen: now,
        is_new: false,
    }
}

#[test]
fn generates_markdown_and_json_without_raw_secrets() {
    let directory = tempfile::tempdir().expect("tempdir");
    let storage = Storage::open(directory.path().join("sentinel.db")).expect("storage");
    storage
        .upsert_process(&process(), "boot", false)
        .expect("process");
    storage
        .sync_services(
            &[service("BaseSvc", r"C:\Program Files\Vendor\svc.exe")],
            false,
        )
        .expect("base service");
    storage
        .create_baseline("Initial / Unreviewed")
        .expect("baseline");
    storage
        .sync_services(
            &[service("NewSvc", r"C:\Users\a\AppData\Local\Temp\svc.exe")],
            true,
        )
        .expect("new service");

    let now = Utc::now();
    let alert = AlertDraft {
        dedup_key: "report-alert".into(),
        rule_id: "SL-0001".into(),
        rule_version: 1,
        rule_name: "Test".into(),
        title: "Test alert".into(),
        severity: Severity::Medium,
        confidence: Confidence::Low,
        score: 41,
        summary: "summary".into(),
        why_flagged: "why".into(),
        false_positive_notes: "notes".into(),
        investigation_steps: vec!["check".into()],
        mitre_attack: vec![],
        entity_key: Some("path:x".into()),
        first_seen: now,
        last_seen: now,
        score_contributions: vec![ScoreContribution {
            label: "base".into(),
            points: 30,
        }],
        evidence: vec![AlertEvidence {
            evidence_key: "report-evidence".into(),
            kind: "process_created".into(),
            summary: "evidence summary".into(),
            observed_at: now,
            ref_id: None,
            details: serde_json::json!({}),
        }],
    };
    storage.upsert_alert(&alert).expect("alert");

    let reports = ReportService::new(directory.path().join("reports"));
    let date = now.date_naive();
    let entry = reports.generate_daily(&storage, date).expect("daily");
    assert!(entry.path.ends_with(".md"));
    let markdown = std::fs::read_to_string(&entry.path).expect("markdown");
    assert!(markdown.contains("Sentinel Local"));
    assert!(markdown.contains("Test alert"));
    assert!(!markdown.contains("hunter2"));
    let json_path = entry.path.replace(".md", ".json");
    let json = std::fs::read_to_string(&json_path).expect("json");
    let value: serde_json::Value = serde_json::from_str(&json).expect("valid json");
    assert_eq!(value["reportType"], "daily");
    assert_eq!(value["readOnly"], true);

    let weekly = reports.generate_weekly(&storage, date).expect("weekly");
    assert!(weekly.path.ends_with(".md"));
    assert!(std::path::Path::new(&weekly.path).exists());
}
