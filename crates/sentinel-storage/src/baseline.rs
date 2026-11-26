use chrono::Utc;
use rusqlite::{Connection, Row, params};
use sentinel_core::model::{BaselineItem, BaselineSummary, Paged, TrustedItem};
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};
use sentinel_core::{Result, SentinelError};

use crate::{Storage, db_error, json_value};

use items::{insert_entity_items, insert_process_items};

mod items;

impl Storage {
    pub(crate) fn baseline_exists_locked(&self, conn: &Connection) -> Result<bool> {
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM baselines", [], |row| row.get(0))
            .map_err(db_error)?;
        Ok(count > 0)
    }

    pub(crate) fn baseline_contains_locked(
        &self,
        conn: &Connection,
        item_type: &str,
        item_key: &str,
    ) -> Result<bool> {
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM baseline_items bi
                 JOIN baselines b ON b.id = bi.baseline_id
                 WHERE b.version = (SELECT MAX(version) FROM baselines)
                   AND bi.item_type = ?1 AND bi.item_key = ?2",
                params![item_type, item_key],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        Ok(count > 0)
    }

    /// Create a new baseline version from the current inventory. The first
    /// baseline is labelled Initial / Unreviewed, never Trusted.
    pub fn create_baseline(&self, label: &str) -> Result<BaselineSummary> {
        let now = now_utc();
        let conn = self.conn.lock();
        let version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) + 1 FROM baselines",
                [],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        conn.execute(
            "INSERT INTO baselines (version, label, status, created_at, notes) VALUES (?1, ?2, 'unreviewed', ?3, '')",
            params![version, label, to_db_time(now)],
        )
        .map_err(db_error)?;
        let baseline_id = conn.last_insert_rowid();

        insert_process_items(&conn, baseline_id, &to_db_time(now))?;
        insert_entity_items(
            &conn,
            baseline_id,
            "service",
            "SELECT name, display_name, image_path, account, last_seen FROM service_snapshots WHERE present = 1",
        )?;
        insert_entity_items(
            &conn,
            baseline_id,
            "task",
            "SELECT task_key, task_name, action_paths_json, principal, last_seen FROM scheduled_task_snapshots WHERE present = 1",
        )?;
        insert_entity_items(
            &conn,
            baseline_id,
            "startup",
            "SELECT entry_key, name, target_path, source, last_seen FROM startup_entries WHERE present = 1",
        )?;
        insert_entity_items(
            &conn,
            baseline_id,
            "driver",
            "SELECT name, display_name, image_path, start_mode, last_seen FROM driver_observations WHERE present = 1",
        )?;

        conn.execute(
            "INSERT INTO audit_log (timestamp, actor, action, detail) VALUES (?1, 'system', 'baseline.create', ?2)",
            params![to_db_time(now), format!("baseline version {version} created as unreviewed")],
        )
        .map_err(db_error)?;
        drop(conn);
        self.baseline_summary()?
            .ok_or_else(|| SentinelError::Other("baseline missing".into()))
    }

    pub fn baseline_summary(&self) -> Result<Option<BaselineSummary>> {
        let conn = self.conn.lock();
        let row = conn
            .query_row(
                "SELECT b.id, b.version, b.label, b.status, b.created_at,
                        (SELECT COUNT(*) FROM baseline_items bi WHERE bi.baseline_id = b.id),
                        (SELECT COUNT(*) FROM baseline_items bi WHERE bi.baseline_id = b.id AND bi.state = 'unreviewed'),
                        (SELECT COUNT(*) FROM baseline_items bi WHERE bi.baseline_id = b.id AND bi.state = 'trusted')
                 FROM baselines b ORDER BY b.version DESC LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, i64>(6)?,
                        row.get::<_, i64>(7)?,
                    ))
                },
            )
            .optional()
            .map_err(db_error)?;
        Ok(row.map(
            |(
                id,
                version,
                label,
                status,
                created_at,
                item_count,
                unreviewed_count,
                trusted_count,
            )| {
                BaselineSummary {
                    id,
                    version,
                    label,
                    status,
                    created_at: parse_db_time(&created_at).unwrap_or_else(now_utc),
                    item_count,
                    unreviewed_count,
                    trusted_count,
                }
            },
        ))
    }

    pub fn list_baseline_items(
        &self,
        state: Option<&str>,
        item_type: Option<&str>,
        limit: i64,
        offset: i64,
        include_all_versions: bool,
    ) -> Result<Paged<BaselineItem>> {
        let limit = limit.clamp(1, 200);
        let offset = offset.max(0);
        let state = state.filter(|value| !value.is_empty());
        let item_type = item_type.filter(|value| !value.is_empty());
        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM baseline_items bi
                 JOIN baselines b ON b.id = bi.baseline_id
                 WHERE (?1 = 1 OR b.version = (SELECT MAX(version) FROM baselines))
                   AND (?2 IS NULL OR bi.state = ?2)
                   AND (?3 IS NULL OR bi.item_type = ?3)",
                params![i64::from(include_all_versions), state, item_type],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut statement = conn
            .prepare(
                "SELECT bi.id, bi.baseline_id, bi.item_type, bi.item_key, bi.display_name,
                        bi.details_json, bi.state, bi.first_seen, bi.last_seen
                 FROM baseline_items bi
                 JOIN baselines b ON b.id = bi.baseline_id
                 WHERE (?1 = 1 OR b.version = (SELECT MAX(version) FROM baselines))
                   AND (?2 IS NULL OR bi.state = ?2)
                   AND (?3 IS NULL OR bi.item_type = ?3)
                 ORDER BY CASE bi.item_type
                    WHEN 'process' THEN 0
                    WHEN 'service' THEN 1
                    WHEN 'startup' THEN 2
                    WHEN 'task' THEN 3
                    WHEN 'driver' THEN 4
                    ELSE 5 END,
                    bi.state, bi.display_name COLLATE NOCASE
                 LIMIT ?4 OFFSET ?5",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(
                params![
                    i64::from(include_all_versions),
                    state,
                    item_type,
                    limit,
                    offset
                ],
                map_baseline_item,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }

    pub fn approve_baseline_item(
        &self,
        id: i64,
        reason: &str,
        expires_days: Option<u32>,
        actor: &str,
    ) -> Result<BaselineItem> {
        let reason = reason.trim();
        if reason.len() < 4 {
            return Err(SentinelError::Validation(
                "a specific approval reason is required".into(),
            ));
        }
        if reason.contains('*') || reason.eq_ignore_ascii_case("trust all") {
            return Err(SentinelError::Validation(
                "broad or wildcard approval is not supported".into(),
            ));
        }
        let now = now_utc();
        let conn = self.conn.lock();
        let (item_type, item_key): (String, String) = conn
            .query_row(
                "SELECT item_type, item_key FROM baseline_items WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => {
                    SentinelError::NotFound(format!("baseline item {id}"))
                }
                other => db_error(other),
            })?;
        conn.execute(
            "UPDATE baseline_items SET state = 'trusted' WHERE id = ?1",
            [id],
        )
        .map_err(db_error)?;
        let expires = expires_days
            .filter(|days| *days > 0)
            .map(|days| now + chrono::Duration::days(i64::from(days.min(3_650))));
        conn.execute(
            "INSERT INTO trusted_items (item_type, item_key, reason, trusted_at, expires_at, active)
             VALUES (?1, ?2, ?3, ?4, ?5, 1)
             ON CONFLICT(item_type, item_key) DO UPDATE SET reason=excluded.reason,
                 trusted_at=excluded.trusted_at, expires_at=excluded.expires_at, active=1",
            params![
                item_type,
                item_key,
                reason,
                to_db_time(now),
                expires.map(to_db_time)
            ],
        )
        .map_err(db_error)?;
        clear_new_flag(&conn, &item_type, &item_key)?;
        conn.execute(
            "INSERT INTO audit_log (timestamp, actor, action, detail) VALUES (?1, ?2, 'baseline.approve', ?3)",
            params![to_db_time(now), actor, format!("{item_type}:{item_key} reason={reason}")],
        )
        .map_err(db_error)?;
        conn.query_row(
            "SELECT id, baseline_id, item_type, item_key, display_name, details_json, state,
                    first_seen, last_seen FROM baseline_items WHERE id = ?1",
            [id],
            map_baseline_item,
        )
        .map_err(db_error)
    }

    pub fn is_trusted(&self, item_type: &str, item_key: &str) -> Result<bool> {
        let conn = self.conn.lock();
        let expires: Option<Option<String>> = conn
            .query_row(
                "SELECT expires_at FROM trusted_items
                 WHERE item_type = ?1 AND item_key = ?2 AND active = 1",
                params![item_type, item_key],
                |row| row.get(0),
            )
            .optional()
            .map_err(db_error)?;
        let Some(expires) = expires else {
            return Ok(false);
        };
        if let Some(expires) = expires
            && let Some(expires_at) = parse_db_time(&expires)
            && expires_at < Utc::now()
        {
            return Ok(false);
        }
        Ok(true)
    }

    pub fn list_trusted_items(&self, limit: i64) -> Result<Vec<TrustedItem>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT id, item_type, item_key, reason, trusted_at, expires_at
                 FROM trusted_items WHERE active = 1 ORDER BY trusted_at DESC LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([limit.clamp(1, 500)], |row| {
                let trusted_at: String = row.get(4)?;
                let expires_at: Option<String> = row.get(5)?;
                Ok(TrustedItem {
                    id: row.get(0)?,
                    item_type: row.get(1)?,
                    item_key: row.get(2)?,
                    reason: row.get(3)?,
                    trusted_at: parse_db_time(&trusted_at).unwrap_or_else(now_utc),
                    expires_at: expires_at.as_deref().and_then(parse_db_time),
                })
            })
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }
}

fn clear_new_flag(conn: &Connection, item_type: &str, item_key: &str) -> Result<()> {
    match item_type {
        "service" => {
            conn.execute(
                "UPDATE service_snapshots SET is_new = 0 WHERE name = ?1",
                [item_key],
            )
            .map_err(db_error)?;
        }
        "task" => {
            conn.execute(
                "UPDATE scheduled_task_snapshots SET is_new = 0 WHERE task_key = ?1",
                [item_key],
            )
            .map_err(db_error)?;
        }
        "startup" => {
            conn.execute(
                "UPDATE startup_entries SET is_new = 0 WHERE entry_key = ?1",
                [item_key],
            )
            .map_err(db_error)?;
        }
        "driver" => {
            conn.execute(
                "UPDATE driver_observations SET is_new = 0 WHERE name = ?1",
                [item_key],
            )
            .map_err(db_error)?;
        }
        _ => {}
    }
    Ok(())
}

fn map_baseline_item(row: &Row<'_>) -> rusqlite::Result<BaselineItem> {
    let details: String = row.get(5)?;
    Ok(BaselineItem {
        id: row.get(0)?,
        baseline_id: row.get(1)?,
        item_type: row.get(2)?,
        item_key: row.get(3)?,
        display_name: row.get(4)?,
        details: json_value(&details).unwrap_or(serde_json::Value::Null),
        state: row.get(6)?,
        first_seen: parse_db_time(&row.get::<_, String>(7)?).unwrap_or_else(now_utc),
        last_seen: parse_db_time(&row.get::<_, String>(8)?).unwrap_or_else(now_utc),
    })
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
