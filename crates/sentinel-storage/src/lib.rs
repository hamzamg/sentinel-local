#![forbid(unsafe_code)]

//! Local SQLite persistence for Sentinel Local.
//!
//! All queries are parameterized. Timestamps are stored as UTC RFC 3339 text.
//! The connection is short-locked; no public method calls another public method
//! while holding the mutex.

mod alerts;
mod baseline;
mod coverage;
mod events;
mod health;
mod migrations;
mod network;
mod overview;
mod persistence;
mod processes;
mod reports;
mod restore;
mod settings;

use std::path::{Path, PathBuf};

use parking_lot::Mutex;
use rusqlite::Connection;
use sentinel_core::{Result, SentinelError};

pub use alerts::AlertFilter;
pub use coverage::{CoverageAction, CoverageActionHistory};
pub use events::EventFilter;
pub use reports::{PruneSummary, ReportData};

/// SQLite-backed application store.
pub struct Storage {
    conn: Mutex<Connection>,
    path: PathBuf,
}

impl Storage {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut conn = Connection::open(&path).map_err(db_error)?;
        configure(&conn)?;
        migrations::apply(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            path,
        })
    }

    pub fn open_in_memory() -> Result<Self> {
        let mut conn = Connection::open_in_memory().map_err(db_error)?;
        configure(&conn)?;
        migrations::apply(&mut conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            path: PathBuf::from(":memory:"),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn integrity_check(&self) -> Result<String> {
        let conn = self.conn.lock();
        conn.query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0))
            .map_err(db_error)
    }

    /// Best-effort WAL checkpoint. Readers can make this a no-op; the caller
    /// treats checkpoint failure as a warning, never data loss.
    pub fn checkpoint(&self) -> Result<()> {
        let conn = self.conn.lock();
        conn.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |_| Ok(()))
            .map_err(db_error)
    }

    /// Checkpoint and truncate the WAL on a clean window close. This is best
    /// effort: a concurrent reader can make it a no-op, never a data loss.
    pub fn checkpoint_truncate(&self) -> Result<()> {
        let conn = self.conn.lock();
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .map_err(db_error)
    }

    pub fn audit(&self, actor: &str, action: &str, detail: &str) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO audit_log (timestamp, actor, action, detail) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![
                sentinel_core::time::to_db_time(sentinel_core::time::now_utc()),
                actor,
                action,
                sentinel_core::util::truncate_chars(detail, 4_096)
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn audit_entries(&self, limit: u32) -> Result<Vec<(String, String, String, String)>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT timestamp, actor, action, detail FROM audit_log ORDER BY id DESC LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([limit.clamp(1, 500)], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }
}

fn configure(conn: &Connection) -> Result<()> {
    // WAL is best-effort: in-memory databases report "memory".
    let _ = conn.query_row("PRAGMA journal_mode=WAL", [], |row| row.get::<_, String>(0));
    conn.busy_timeout(std::time::Duration::from_secs(5))
        .map_err(db_error)?;
    conn.execute_batch(
        "PRAGMA synchronous=NORMAL;
         PRAGMA foreign_keys=ON;
         PRAGMA temp_store=MEMORY;
         PRAGMA wal_autocheckpoint=1000;",
    )
    .map_err(db_error)?;
    Ok(())
}

pub(crate) fn db_error(error: rusqlite::Error) -> SentinelError {
    SentinelError::Database(error.to_string())
}

pub(crate) fn json_string<T: serde::Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(SentinelError::from)
}

pub(crate) fn json_value<T: serde::de::DeserializeOwned>(value: &str) -> Result<T> {
    serde_json::from_str(value).map_err(SentinelError::from)
}

pub(crate) fn content_hash<T: serde::Serialize>(value: &T) -> Result<String> {
    let json = json_string(value)?;
    Ok(sentinel_core::util::stable_key(&[&json]))
}
