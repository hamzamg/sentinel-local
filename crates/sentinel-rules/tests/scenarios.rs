//! Safe detection scenarios using synthetic facts only. No malware is created
//! or executed. These tests exercise the shipped TOML rules as a set.

use chrono::Utc;
use sentinel_core::model::{EventRecord, Fact, SignatureStatus};
use sentinel_core::paths::PathScope;
use sentinel_rules::{EvalContext, RuleSet};

fn rules() -> RuleSet {
    let directory =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/detection-rules");
    RuleSet::load_dir(&directory).expect("shipped rules load")
}

fn context() -> EvalContext {
    EvalContext {
        sysmon_present: false,
        trusted: false,
        history: Vec::new(),
        account_event_count: 0,
    }
}

fn hit_ids(set: &RuleSet, fact: &Fact, context: &EvalContext) -> Vec<String> {
    set.evaluate(fact, context)
        .into_iter()
        .map(|hit| hit.rule_id)
        .collect()
}

fn process_fact(name: &str, path: &str, scope: PathScope, signature: SignatureStatus) -> Fact {
    let mut fact = Fact::new(
        "process_created",
        format!("path:{}", path.to_ascii_lowercase()),
        name,
    );
    fact.image_path = Some(path.into());
    fact.path_scope = scope;
    fact.signature_status = signature;
    fact.command_line = Some(format!("{name} --test"));
    fact
}

#[test]
fn user_writable_unsigned_process_triggers_rule_one() {
    let set = rules();
    let mut fact = process_fact(
        "sample.exe",
        r"C:\Users\a\AppData\Local\Temp\sample.exe",
        PathScope::Temp,
        SignatureStatus::Unsigned,
    );
    fact.details.insert("baseline_new".into(), "true".into());
    let ids = hit_ids(&set, &fact, &context());
    assert!(ids.contains(&"SL-0001".to_string()), "{ids:?}");
}

#[test]
fn signed_windows_process_does_not_trigger_rule_one() {
    let set = rules();
    let fact = process_fact(
        "svchost.exe",
        r"C:\Windows\System32\svchost.exe",
        PathScope::Windows,
        SignatureStatus::Valid,
    );
    assert!(!hit_ids(&set, &fact, &context()).contains(&"SL-0001".to_string()));
}

#[test]
fn new_user_writable_service_triggers_persistence_rules() {
    let set = rules();
    let mut fact = Fact::new(
        "service_created",
        "path:c:\\users\\a\\appdata\\local\\temp\\svc.exe",
        "NewSvc",
    );
    fact.image_path = Some(r"C:\Users\a\AppData\Local\Temp\svc.exe".into());
    fact.path_scope = PathScope::Temp;
    fact.signature_status = SignatureStatus::Unknown;
    fact.source = "service".into();
    fact.account = Some("LocalSystem".into());
    fact.details.insert("service_name".into(), "NewSvc".into());
    let ids = hit_ids(&set, &fact, &context());
    assert!(ids.contains(&"SL-0002".to_string()), "{ids:?}");
    assert!(ids.contains(&"SL-0006".to_string()), "{ids:?}");
    assert!(ids.contains(&"SL-0007".to_string()), "{ids:?}");
}

#[test]
fn startup_change_correlates_with_new_process() {
    let set = rules();
    let entity = "path:c:\\users\\a\\appdata\\local\\temp\\sample.exe";
    let now = Utc::now();
    let process = {
        let mut event = EventRecord::new("process_created", "process", "sample.exe");
        event.event_key = "process-1".into();
        event.timestamp = now - chrono::Duration::seconds(60);
        event.entity_key = Some(entity.into());
        event
    };
    let mut startup = Fact::new("startup_created", entity, "Sample");
    startup.timestamp = now;
    startup.path_scope = PathScope::Temp;
    startup.image_path = Some(r"C:\Users\a\AppData\Local\Temp\sample.exe".into());
    startup.signature_status = SignatureStatus::Unsigned;
    startup.source = "startup".into();
    let mut ctx = context();
    ctx.history = vec![process];
    let ids = hit_ids(&set, &startup, &ctx);
    assert!(ids.contains(&"SL-0003".to_string()), "{ids:?}");
}

#[test]
fn encoded_scripting_command_triggers_rule_four() {
    let set = rules();
    let mut fact = process_fact(
        "powershell.exe",
        r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe",
        PathScope::Windows,
        SignatureStatus::Valid,
    );
    fact.command_line =
        Some("powershell.exe -NoProfile -EncodedCommand SQBFAFgA -WindowStyle Hidden".into());
    let ids = hit_ids(&set, &fact, &context());
    assert!(ids.contains(&"SL-0004".to_string()), "{ids:?}");
}

#[test]
fn benign_powershell_does_not_trigger_rule_four() {
    let set = rules();
    let mut fact = process_fact(
        "powershell.exe",
        r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe",
        PathScope::Windows,
        SignatureStatus::Valid,
    );
    fact.command_line = Some("powershell.exe -NoProfile -File C:\\Scripts\\maintenance.ps1".into());
    assert!(!hit_ids(&set, &fact, &context()).contains(&"SL-0004".to_string()));
}

#[test]
fn repeated_external_connection_triggers_rule_five() {
    let set = rules();
    let mut fact = Fact::new("network_repeated", "path:c:\\tools\\agent.exe", "agent.exe");
    fact.image_path = Some(r"D:\Tools\agent.exe".into());
    fact.path_scope = PathScope::Other;
    fact.signature_status = SignatureStatus::Unknown;
    fact.remote_address = Some("8.8.8.8".into());
    fact.remote_port = Some(443);
    fact.details.insert("session_count".into(), "5".into());
    fact.source = "network".into();
    let ids = hit_ids(&set, &fact, &context());
    assert!(ids.contains(&"SL-0005".to_string()), "{ids:?}");
}

#[test]
fn security_control_change_triggers_rule_eight() {
    let set = rules();
    let mut fact = Fact::new("service_changed", "service:windefend", "WinDefend");
    fact.source = "service".into();
    fact.details
        .insert("service_name".into(), "WinDefend".into());
    fact.path_scope = PathScope::Windows;
    fact.signature_status = SignatureStatus::Valid;
    let ids = hit_ids(&set, &fact, &context());
    assert!(ids.contains(&"SL-0008".to_string()), "{ids:?}");
}

#[test]
fn failed_logon_threshold_triggers_rule_nine() {
    let set = rules();
    let mut fact = Fact::new("logon_failed", "account:alice", "alice");
    fact.account = Some("alice".into());
    fact.details.insert("event_id".into(), "4625".into());
    let mut ctx = context();
    ctx.account_event_count = 4;
    let ids = hit_ids(&set, &fact, &ctx);
    assert!(ids.contains(&"SL-0009".to_string()), "{ids:?}");
}

#[test]
fn security_log_clear_triggers_rule_ten() {
    let set = rules();
    let mut fact = Fact::new("security_log_cleared", "eventlog:security", "Security log");
    fact.details.insert("event_id".into(), "1102".into());
    let ids = hit_ids(&set, &fact, &context());
    assert!(ids.contains(&"SL-0010".to_string()), "{ids:?}");
}

#[test]
fn unusual_driver_triggers_rule_eleven() {
    let set = rules();
    let mut fact = Fact::new(
        "driver_created",
        "path:c:\\users\\a\\temp\\test.sys",
        "test",
    );
    fact.image_path = Some(r"C:\Users\a\AppData\Local\Temp\test.sys".into());
    fact.path_scope = PathScope::Temp;
    fact.signature_status = SignatureStatus::Unknown;
    fact.source = "driver".into();
    let ids = hit_ids(&set, &fact, &context());
    assert!(ids.contains(&"SL-0011".to_string()), "{ids:?}");
}

#[test]
fn correlated_chain_triggers_rule_twelve() {
    let set = rules();
    let entity = "path:c:\\users\\a\\appdata\\local\\temp\\chain.exe";
    let now = Utc::now();
    let process = {
        let mut event = EventRecord::new("process_created", "process", "chain.exe");
        event.event_key = "process-chain".into();
        event.timestamp = now - chrono::Duration::seconds(120);
        event.entity_key = Some(entity.into());
        event
    };
    let persistence = {
        let mut event = EventRecord::new("startup_created", "startup", "chain");
        event.event_key = "startup-chain".into();
        event.timestamp = now - chrono::Duration::seconds(60);
        event.entity_key = Some(entity.into());
        event
    };
    let mut network = Fact::new("network_connected", entity, "chain.exe");
    network.timestamp = now;
    network.image_path = Some(r"C:\Users\a\AppData\Local\Temp\chain.exe".into());
    network.path_scope = PathScope::Temp;
    network.signature_status = SignatureStatus::Unsigned;
    network.remote_address = Some("203.0.113.9".into());
    network.remote_port = Some(443);
    network.source = "network".into();
    let mut ctx = context();
    ctx.history = vec![process, persistence];
    let ids = hit_ids(&set, &network, &ctx);
    assert!(ids.contains(&"SL-0012".to_string()), "{ids:?}");
}
