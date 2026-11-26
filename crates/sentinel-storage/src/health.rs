use chrono::{DateTime, Utc};
use rusqlite::params;
use sentinel_core::Result;
use sentinel_core::model::{HealthState, SourceHealth};
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};

use crate::{Storage, db_error};

#[derive(Debug, Clone)]
pub struct Checkpoint {
    pub source: String,
    pub checkpoint: Option<String>,
    pub updated_at: Option<DateTime<Utc>>,
    pub state: HealthState,
    pub last_error: Option<String>,
    pub last_success: Option<DateTime<Utc>>,
    pub gap_count: i64,
    pub last_gap_at: Option<DateTime<Utc>>,
    pub last_gap_detail: Option<String>,
}

impl Storage {
    pub fn mark_health(
        &self,
        source: &str,
        state: HealthState,
        error: Option<&str>,
        coverage_note: &str,
    ) -> Result<()> {
        let now = now_utc();
        let conn = self.conn.lock();
        let previous_failures: i64 = conn
            .query_row(
                "SELECT consecutive_failures FROM source_health WHERE source = ?1",
                [source],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?
            .unwrap_or(0);
        let healthy = state == HealthState::Healthy;
        let failures = if healthy { 0 } else { previous_failures + 1 };
        let last_success = if healthy { Some(to_db_time(now)) } else { None };
        conn.execute(
            "INSERT INTO source_health
                (source, state, last_attempt, last_success, last_error, consecutive_failures, coverage_note, dropped_events, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?3)
             ON CONFLICT(source) DO UPDATE SET
                state=excluded.state,
                last_attempt=excluded.last_attempt,
                last_success=COALESCE(excluded.last_success, source_health.last_success),
                last_error=excluded.last_error,
                consecutive_failures=excluded.consecutive_failures,
                coverage_note=excluded.coverage_note,
                updated_at=excluded.updated_at",
            params![
                source,
                state.as_str(),
                to_db_time(now),
                last_success,
                error.map(|value| sentinel_core::util::truncate_chars(value, 500)),
                failures,
                coverage_note
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn record_dropped(&self, source: &str, count: u64) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE source_health SET dropped_events = dropped_events + ?2 WHERE source = ?1",
            params![source, count.min(i64::MAX as u64) as i64],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn list_health(&self) -> Result<Vec<SourceHealth>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT source, state, last_attempt, last_success, last_error,
                        consecutive_failures, coverage_note, dropped_events
                 FROM source_health ORDER BY source",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([], |row| {
                let attempt: Option<String> = row.get(2)?;
                let success: Option<String> = row.get(3)?;
                Ok(SourceHealth {
                    source: row.get(0)?,
                    state: HealthState::from_str_lossy(&row.get::<_, String>(1)?),
                    last_attempt: attempt.as_deref().and_then(parse_db_time),
                    last_success: success.as_deref().and_then(parse_db_time),
                    last_error: row.get(4)?,
                    consecutive_failures: row.get::<_, i64>(5)?.max(0) as u32,
                    coverage_note: row.get(6)?,
                    dropped_events: row.get::<_, i64>(7)?.max(0) as u64,
                })
            })
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }

    pub fn get_checkpoint(&self, source: &str) -> Result<Option<Checkpoint>> {
        let conn = self.conn.lock();
        let row = conn
            .query_row(
                "SELECT source, checkpoint, updated_at, state, last_error, last_success,
                        gap_count, last_gap_at, last_gap_detail
                 FROM collection_checkpoints WHERE source = ?1",
                [source],
                |row| {
                    let updated: String = row.get(2)?;
                    let last_success: Option<String> = row.get(5)?;
                    let last_gap: Option<String> = row.get(7)?;
                    Ok(Checkpoint {
                        source: row.get(0)?,
                        checkpoint: row.get(1)?,
                        updated_at: parse_db_time(&updated),
                        state: HealthState::from_str_lossy(&row.get::<_, String>(3)?),
                        last_error: row.get(4)?,
                        last_success: last_success.as_deref().and_then(parse_db_time),
                        gap_count: row.get(6)?,
                        last_gap_at: last_gap.as_deref().and_then(parse_db_time),
                        last_gap_detail: row.get(8)?,
                    })
                },
            )
            .optional()
            .map_err(db_error)?;
        Ok(row)
    }

    pub fn set_checkpoint(
        &self,
        source: &str,
        checkpoint: &str,
        state: HealthState,
        error: Option<&str>,
    ) -> Result<()> {
        let now = to_db_time(now_utc());
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO collection_checkpoints
                (source, checkpoint, updated_at, state, last_error, last_success)
             VALUES (?1, ?2, ?3, ?4, ?5, ?3)
             ON CONFLICT(source) DO UPDATE SET
                checkpoint=excluded.checkpoint,
                updated_at=excluded.updated_at,
                state=excluded.state,
                last_error=excluded.last_error,
                last_success=CASE WHEN excluded.state = 'healthy' THEN excluded.updated_at ELSE collection_checkpoints.last_success END",
            params![source, checkpoint, now, state.as_str(), error],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn record_gap(&self, source: &str, detail: &str) -> Result<()> {
        let now = to_db_time(now_utc());
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO collection_checkpoints
                (source, checkpoint, updated_at, state, gap_count, last_gap_at, last_gap_detail)
             VALUES (?1, NULL, ?2, 'degraded', 1, ?2, ?3)
             ON CONFLICT(source) DO UPDATE SET
                gap_count=collection_checkpoints.gap_count + 1,
                last_gap_at=excluded.last_gap_at,
                last_gap_detail=excluded.last_gap_detail,
                updated_at=excluded.updated_at,
                state='degraded'",
            params![
                source,
                now,
                sentinel_core::util::truncate_chars(detail, 1_000)
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn total_gap_count(&self) -> Result<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COALESCE(SUM(gap_count), 0) FROM collection_checkpoints",
            [],
            |row| row.get(0),
        )
        .map_err(db_error)
    }

    pub fn total_dropped_events(&self) -> Result<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COALESCE(SUM(dropped_events), 0) FROM source_health",
            [],
            |row| row.get(0),
        )
        .map_err(db_error)
    }
}

trait OptionalRow<T> {
    fn optional(self) -> std::result::Result<Option<T>, rusqlite::Error>;
}

impl<T> OptionalRow<T> for std::result::Result<T, rusqlite::Error> {
    fn optional(self) -> std::result::Result<Option<T>, rusqlite::Error> {
        match self {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(error),
        }
    }
}
