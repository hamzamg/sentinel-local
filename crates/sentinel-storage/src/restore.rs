use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};
use sentinel_core::{Result, SentinelError};

use crate::{Storage, db_error};

impl Storage {
    /// Replace the live database with a validated local backup using SQLite's
    /// online backup API. The caller should restart the process afterwards so
    /// in-memory settings, rules and collector state are rebuilt.
    pub fn restore_from(&self, path: &Path) -> Result<()> {
        let source = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(db_error)?;
        let integrity: String = source
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .map_err(db_error)?;
        if integrity != "ok" {
            return Err(SentinelError::Validation(
                "backup failed the SQLite integrity check".into(),
            ));
        }
        let has_migrations: i64 = source
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='schema_migrations'",
                [],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        if has_migrations == 0 {
            return Err(SentinelError::Validation(
                "selected file is not a Sentinel Local database".into(),
            ));
        }
        let source_version: i64 = source
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut conn = self.conn.lock();
        let current_version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        if source_version > current_version {
            return Err(SentinelError::Validation(
                "backup schema is newer than this application".into(),
            ));
        }
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(db_error)?;
        let backup = rusqlite::backup::Backup::new(&source, &mut conn).map_err(db_error)?;
        backup
            .run_to_completion(100, Duration::from_millis(10), None)
            .map_err(db_error)?;
        drop(backup);
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(db_error)?;
        Ok(())
    }
}
