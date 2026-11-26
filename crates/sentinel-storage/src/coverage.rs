use chrono::{DateTime, Utc};
use rusqlite::params;
use sentinel_core::Result;
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};
use serde::{Deserialize, Serialize};

use crate::{Storage, db_error};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageAction {
    pub action: String,
    pub enabled: bool,
    pub applied_at: DateTime<Utc>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverageActionHistory {
    pub id: i64,
    pub action: String,
    pub enabled: bool,
    pub applied_at: DateTime<Utc>,
    pub before_state: Option<String>,
    pub after_state: Option<String>,
    pub backup_path: Option<String>,
    pub backup_sha256: Option<String>,
    pub detail: Option<String>,
}

impl Storage {
    /// Update the current per-action state and append an immutable history row.
    #[allow(clippy::too_many_arguments)]
    pub fn record_coverage_action(
        &self,
        action: &str,
        enabled: bool,
        before_state: Option<&str>,
        after_state: Option<&str>,
        backup_path: Option<&str>,
        backup_sha256: Option<&str>,
        detail: Option<&str>,
    ) -> Result<CoverageActionHistory> {
        let applied_at = now_utc();
        let mut conn = self.conn.lock();
        let transaction = conn.transaction().map_err(db_error)?;
        transaction
            .execute(
                "INSERT INTO coverage_actions (action, enabled, applied_at, detail)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(action) DO UPDATE SET
                   enabled=excluded.enabled,
                   applied_at=excluded.applied_at,
                   detail=excluded.detail",
                params![action, i64::from(enabled), to_db_time(applied_at), detail],
            )
            .map_err(db_error)?;
        transaction
            .execute(
                "INSERT INTO coverage_action_history (
                    action, enabled, applied_at, before_state, after_state,
                    backup_path, backup_sha256, detail
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    action,
                    i64::from(enabled),
                    to_db_time(applied_at),
                    before_state,
                    after_state,
                    backup_path,
                    backup_sha256,
                    detail
                ],
            )
            .map_err(db_error)?;
        let id = transaction.last_insert_rowid();
        transaction.commit().map_err(db_error)?;
        Ok(CoverageActionHistory {
            id,
            action: action.to_string(),
            enabled,
            applied_at,
            before_state: before_state.map(str::to_string),
            after_state: after_state.map(str::to_string),
            backup_path: backup_path.map(str::to_string),
            backup_sha256: backup_sha256.map(str::to_string),
            detail: detail.map(str::to_string),
        })
    }

    pub fn save_coverage_action(
        &self,
        action: &str,
        enabled: bool,
        detail: Option<&str>,
    ) -> Result<CoverageAction> {
        let applied_at = now_utc();
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO coverage_actions (action, enabled, applied_at, detail)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(action) DO UPDATE SET
               enabled=excluded.enabled,
               applied_at=excluded.applied_at,
               detail=excluded.detail",
            params![action, i64::from(enabled), to_db_time(applied_at), detail],
        )
        .map_err(db_error)?;
        Ok(CoverageAction {
            action: action.to_string(),
            enabled,
            applied_at,
            detail: detail.map(str::to_string),
        })
    }

    pub fn list_coverage_actions(&self) -> Result<Vec<CoverageAction>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT action, enabled, applied_at, detail
                 FROM coverage_actions ORDER BY action",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(CoverageAction {
                    action: row.get(0)?,
                    enabled: row.get::<_, i64>(1)? != 0,
                    applied_at: parse_db_time(&row.get::<_, String>(2)?).unwrap_or_else(now_utc),
                    detail: row.get(3)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }

    pub fn list_coverage_history(&self, limit: i64) -> Result<Vec<CoverageActionHistory>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT id, action, enabled, applied_at, before_state, after_state,
                        backup_path, backup_sha256, detail
                 FROM coverage_action_history
                 ORDER BY id DESC LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([limit.clamp(1, 500)], |row| {
                Ok(CoverageActionHistory {
                    id: row.get(0)?,
                    action: row.get(1)?,
                    enabled: row.get::<_, i64>(2)? != 0,
                    applied_at: parse_db_time(&row.get::<_, String>(3)?).unwrap_or_else(now_utc),
                    before_state: row.get(4)?,
                    after_state: row.get(5)?,
                    backup_path: row.get(6)?,
                    backup_sha256: row.get(7)?,
                    detail: row.get(8)?,
                })
            })
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }
}
