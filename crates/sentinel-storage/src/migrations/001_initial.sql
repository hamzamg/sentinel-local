CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS process_observations (
    identity TEXT PRIMARY KEY,
    boot_id TEXT NOT NULL,
    pid INTEGER NOT NULL,
    parent_pid INTEGER,
    name TEXT NOT NULL,
    image_path TEXT,
    user_name TEXT,
    session_id INTEGER,
    creation_time TEXT,
    command_line TEXT,
    signature_status TEXT NOT NULL,
    signer TEXT,
    signature_checked_at TEXT,
    signature_error TEXT,
    sha256 TEXT,
    path_scope TEXT NOT NULL,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL,
    is_new INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_process_last_seen ON process_observations(last_seen);
CREATE INDEX IF NOT EXISTS idx_process_name ON process_observations(name);
CREATE INDEX IF NOT EXISTS idx_process_path ON process_observations(image_path);

CREATE TABLE IF NOT EXISTS process_relationships (
    parent_identity TEXT NOT NULL,
    child_identity TEXT NOT NULL,
    observed_at TEXT NOT NULL,
    PRIMARY KEY (parent_identity, child_identity)
);

CREATE TABLE IF NOT EXISTS network_connections (
    identity TEXT PRIMARY KEY,
    boot_id TEXT NOT NULL,
    pid INTEGER NOT NULL,
    process_name TEXT,
    image_path TEXT,
    protocol TEXT NOT NULL,
    local_address TEXT NOT NULL,
    local_port INTEGER NOT NULL,
    remote_address TEXT,
    remote_port INTEGER,
    state TEXT NOT NULL,
    path_scope TEXT NOT NULL,
    is_external INTEGER NOT NULL DEFAULT 0,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL,
    session_count INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS idx_network_last_seen ON network_connections(last_seen);
CREATE INDEX IF NOT EXISTS idx_network_pid ON network_connections(pid);
CREATE INDEX IF NOT EXISTS idx_network_remote ON network_connections(remote_address);
CREATE INDEX IF NOT EXISTS idx_network_external ON network_connections(is_external);

CREATE TABLE IF NOT EXISTS dns_queries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_key TEXT NOT NULL UNIQUE,
    timestamp TEXT NOT NULL,
    process_guid TEXT,
    image_path TEXT,
    query_name TEXT NOT NULL,
    query_status TEXT,
    query_results TEXT,
    source TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_dns_timestamp ON dns_queries(timestamp);
CREATE INDEX IF NOT EXISTS idx_dns_query ON dns_queries(query_name);

CREATE TABLE IF NOT EXISTS service_snapshots (
    name TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    state TEXT NOT NULL,
    start_mode TEXT NOT NULL,
    account TEXT NOT NULL,
    image_path TEXT,
    command_line TEXT,
    signature_status TEXT NOT NULL,
    signer TEXT,
    content_hash TEXT NOT NULL,
    present INTEGER NOT NULL DEFAULT 1,
    is_new INTEGER NOT NULL DEFAULT 0,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_services_present ON service_snapshots(present);
CREATE INDEX IF NOT EXISTS idx_services_new ON service_snapshots(is_new);

CREATE TABLE IF NOT EXISTS scheduled_task_snapshots (
    task_key TEXT PRIMARY KEY,
    task_path TEXT NOT NULL,
    task_name TEXT NOT NULL,
    state TEXT NOT NULL,
    author TEXT,
    principal TEXT,
    run_level TEXT,
    action_paths_json TEXT NOT NULL,
    action_summaries_json TEXT NOT NULL,
    triggers_json TEXT NOT NULL,
    last_run TEXT,
    next_run TEXT,
    last_result INTEGER,
    content_hash TEXT NOT NULL,
    present INTEGER NOT NULL DEFAULT 1,
    is_new INTEGER NOT NULL DEFAULT 0,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_tasks_present ON scheduled_task_snapshots(present);
CREATE INDEX IF NOT EXISTS idx_tasks_new ON scheduled_task_snapshots(is_new);

CREATE TABLE IF NOT EXISTS startup_entries (
    entry_key TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    location TEXT NOT NULL,
    source TEXT NOT NULL,
    target_path TEXT,
    command_line TEXT,
    signature_status TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    present INTEGER NOT NULL DEFAULT 1,
    is_new INTEGER NOT NULL DEFAULT 0,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_startup_present ON startup_entries(present);
CREATE INDEX IF NOT EXISTS idx_startup_new ON startup_entries(is_new);

CREATE TABLE IF NOT EXISTS driver_observations (
    driver_key TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    display_name TEXT NOT NULL,
    state TEXT NOT NULL,
    start_mode TEXT NOT NULL,
    image_path TEXT,
    signature_status TEXT NOT NULL,
    signer TEXT,
    content_hash TEXT NOT NULL,
    present INTEGER NOT NULL DEFAULT 1,
    is_new INTEGER NOT NULL DEFAULT 0,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_drivers_present ON driver_observations(present);
CREATE INDEX IF NOT EXISTS idx_drivers_new ON driver_observations(is_new);

CREATE TABLE IF NOT EXISTS security_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    event_key TEXT NOT NULL UNIQUE,
    timestamp TEXT NOT NULL,
    channel TEXT NOT NULL,
    provider TEXT NOT NULL,
    event_id INTEGER NOT NULL,
    level TEXT NOT NULL,
    kind TEXT NOT NULL,
    summary TEXT NOT NULL,
    source TEXT NOT NULL,
    entity_key TEXT,
    process_id INTEGER,
    process_guid TEXT,
    image_path TEXT,
    user_name TEXT,
    remote_address TEXT,
    remote_port INTEGER,
    account TEXT,
    payload_json TEXT NOT NULL,
    confidence_note TEXT,
    ingested_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_events_timestamp ON security_events(timestamp);
CREATE INDEX IF NOT EXISTS idx_events_kind ON security_events(kind);
CREATE INDEX IF NOT EXISTS idx_events_entity ON security_events(entity_key, timestamp);
CREATE INDEX IF NOT EXISTS idx_events_pid ON security_events(process_id);
CREATE INDEX IF NOT EXISTS idx_events_account ON security_events(account);

CREATE TABLE IF NOT EXISTS alerts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    dedup_key TEXT NOT NULL,
    rule_id TEXT NOT NULL,
    rule_version INTEGER NOT NULL,
    rule_name TEXT NOT NULL,
    title TEXT NOT NULL,
    severity TEXT NOT NULL,
    confidence TEXT NOT NULL,
    score INTEGER NOT NULL,
    status TEXT NOT NULL,
    summary TEXT NOT NULL,
    why_flagged TEXT NOT NULL,
    false_positive_notes TEXT NOT NULL,
    investigation_steps_json TEXT NOT NULL,
    mitre_attack_json TEXT NOT NULL,
    entity_key TEXT,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL,
    evidence_count INTEGER NOT NULL DEFAULT 0,
    notes TEXT NOT NULL DEFAULT '',
    score_contributions_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_alerts_status ON alerts(status);
CREATE INDEX IF NOT EXISTS idx_alerts_severity ON alerts(severity);
CREATE INDEX IF NOT EXISTS idx_alerts_rule ON alerts(rule_id);
CREATE INDEX IF NOT EXISTS idx_alerts_first_seen ON alerts(first_seen);
CREATE INDEX IF NOT EXISTS idx_alerts_dedup ON alerts(dedup_key, status);

CREATE TABLE IF NOT EXISTS alert_evidence (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    alert_id INTEGER NOT NULL REFERENCES alerts(id) ON DELETE CASCADE,
    evidence_key TEXT NOT NULL,
    kind TEXT NOT NULL,
    summary TEXT NOT NULL,
    observed_at TEXT NOT NULL,
    ref_id TEXT,
    payload_json TEXT NOT NULL,
    UNIQUE (alert_id, evidence_key)
);
CREATE INDEX IF NOT EXISTS idx_evidence_alert ON alert_evidence(alert_id);
CREATE INDEX IF NOT EXISTS idx_evidence_ref ON alert_evidence(ref_id);

CREATE TABLE IF NOT EXISTS baselines (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    version INTEGER NOT NULL UNIQUE,
    label TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at TEXT NOT NULL,
    notes TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS baseline_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    baseline_id INTEGER NOT NULL REFERENCES baselines(id) ON DELETE CASCADE,
    item_type TEXT NOT NULL,
    item_key TEXT NOT NULL,
    display_name TEXT NOT NULL,
    details_json TEXT NOT NULL,
    state TEXT NOT NULL,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL,
    UNIQUE (baseline_id, item_type, item_key)
);
CREATE INDEX IF NOT EXISTS idx_baseline_items_type ON baseline_items(item_type, state);
CREATE INDEX IF NOT EXISTS idx_baseline_items_key ON baseline_items(item_type, item_key);

CREATE TABLE IF NOT EXISTS trusted_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    item_type TEXT NOT NULL,
    item_key TEXT NOT NULL,
    reason TEXT NOT NULL,
    trusted_at TEXT NOT NULL,
    expires_at TEXT,
    active INTEGER NOT NULL DEFAULT 1,
    UNIQUE (item_type, item_key)
);
CREATE INDEX IF NOT EXISTS idx_trusted_active ON trusted_items(item_type, item_key, active);

CREATE TABLE IF NOT EXISTS detection_rules (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    version INTEGER NOT NULL,
    severity TEXT NOT NULL,
    data_sources_json TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    enabled INTEGER NOT NULL,
    loaded_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS collection_checkpoints (
    source TEXT PRIMARY KEY,
    checkpoint TEXT,
    updated_at TEXT NOT NULL,
    state TEXT NOT NULL,
    last_error TEXT,
    last_success TEXT,
    gap_count INTEGER NOT NULL DEFAULT 0,
    last_gap_at TEXT,
    last_gap_detail TEXT
);

CREATE TABLE IF NOT EXISTS source_health (
    source TEXT PRIMARY KEY,
    state TEXT NOT NULL,
    last_attempt TEXT,
    last_success TEXT,
    last_error TEXT,
    consecutive_failures INTEGER NOT NULL DEFAULT 0,
    coverage_note TEXT NOT NULL,
    dropped_events INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS application_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS latest_snapshots (
    kind TEXT PRIMARY KEY,
    payload TEXT NOT NULL,
    collected_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp TEXT NOT NULL,
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    detail TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_audit_timestamp ON audit_log(timestamp);

CREATE TABLE IF NOT EXISTS report_runs (
    kind TEXT NOT NULL,
    period TEXT NOT NULL,
    path TEXT NOT NULL,
    generated_at TEXT NOT NULL,
    PRIMARY KEY (kind, period)
);
