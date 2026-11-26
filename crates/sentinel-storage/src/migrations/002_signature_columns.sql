ALTER TABLE scheduled_task_snapshots ADD COLUMN signature_status TEXT NOT NULL DEFAULT 'unknown';
ALTER TABLE scheduled_task_snapshots ADD COLUMN signer TEXT;
ALTER TABLE startup_entries ADD COLUMN signer TEXT;
