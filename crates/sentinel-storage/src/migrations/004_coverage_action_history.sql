CREATE TABLE IF NOT EXISTS coverage_action_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    action TEXT NOT NULL,
    enabled INTEGER NOT NULL,
    applied_at TEXT NOT NULL,
    before_state TEXT,
    after_state TEXT,
    backup_path TEXT,
    backup_sha256 TEXT,
    detail TEXT
);
CREATE INDEX IF NOT EXISTS idx_coverage_action_history_applied
    ON coverage_action_history(applied_at DESC);
