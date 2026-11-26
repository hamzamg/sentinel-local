# Backup and Restore

## What is stored

`%LOCALAPPDATA%\local.sentinel.monitor\sentinel.db` contains normalized telemetry,
alerts, evidence, baseline/trust approvals, settings, checkpoints, reports index
and audit log.

Also local:

- `reports/` — Markdown/JSON reports.
- `exports/` — manually saved evidence exports.
- `backups/` — consistent SQLite backup files and `auditpol` policy backups created by the admin coverage approval flow.
- `rules/` — editable TOML rule copies.
- `logs/` — application logs.

## Backup from the app

Settings → Data and privacy → **Back up database**.

- Uses SQLite `VACUUM INTO`, so the copy is consistent even with WAL active.
- Refuses to overwrite an existing file.
- Writes `backups/sentinel-backup-YYYYMMDD-HHMMSS.db`.
- Records the path in the local audit log.
- Does not change Windows settings.

Verify a backup before relying on it (close the app first if restoring):

```powershell
# Optional read-only verification with sqlite3 if available:
sqlite3 "$env:LOCALAPPDATA\local.sentinel.monitor\backups\YOUR-BACKUP.db" "PRAGMA integrity_check;"
```

The app also shows its live database integrity check in **Data Sources & Health**.

## Restore from the app

Settings ? Data & backup lists local `.db` backups.

1. Select **Restore** for the chosen backup.
2. Type exactly `RESTORE LOCAL BACKUP`.
3. Confirm. Sentinel writes a safety copy first, validates the backup with
   SQLite `integrity_check`, copies it through SQLite's online backup API,
   records the action and restarts.

The backup must be a Sentinel Local database with a schema no newer than the
running application. The app never accepts an arbitrary path from the WebView.

## Manual restore fallback

Use this only if the in-app restore cannot run:

1. **Close Sentinel Local completely.**
2. Preserve the current database:
   ```powershell
   $dir = "$env:LOCALAPPDATA\local.sentinel.monitor"
   Copy-Item "$dir\sentinel.db" "$dir\sentinel.db.before-restore" -Force
   Copy-Item "$dir\sentinel.db-wal" "$dir\sentinel.db-wal.before-restore" -Force -ErrorAction SilentlyContinue
   Copy-Item "$dir\sentinel.db-shm" "$dir\sentinel.db-shm.before-restore" -Force -ErrorAction SilentlyContinue
   ```
3. Copy the verified backup into place:
   ```powershell
   Copy-Item "$dir\backups\YOUR-BACKUP.db" "$dir\sentinel.db" -Force
   Remove-Item "$dir\sentinel.db-wal","$dir\sentinel.db-shm" -Force -ErrorAction SilentlyContinue
   ```
4. Start Sentinel Local and verify the Overview and Data Sources & Health pages.
5. Run the database integrity check. If it fails, stop and restore the
   `.before-restore` copy.

## Retention and open alerts

- Default retention is 30 days (configurable 1–365).
- Open alerts and evidence are preserved.
- Process/network pruning is skipped while any alert is open.
- Closed alerts older than the retention window may be pruned.
- Every prune operation is summarized in the local audit log.

## What is not included

- Windows Event Logs, Defender history or other Windows data are not backed up
  or modified by Sentinel Local.
- Reports and exports are separate files; back them up if they are evidence for
  an active case.
- The database is not encrypted. Protect the OS account and use disk encryption
  where appropriate.
