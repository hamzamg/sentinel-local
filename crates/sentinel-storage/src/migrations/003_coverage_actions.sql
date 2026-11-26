CREATE TABLE IF NOT EXISTS coverage_actions (
    action TEXT PRIMARY KEY,
    enabled INTEGER NOT NULL,
    applied_at TEXT NOT NULL,
    detail TEXT
);
