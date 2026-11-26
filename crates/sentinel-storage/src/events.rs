use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use rusqlite::{Row, params};
use sentinel_core::Result;
use sentinel_core::model::{EventRecord, Fact, Paged};
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};
use sentinel_core::util::stable_key;
use serde::{Deserialize, Serialize};

use crate::{Storage, db_error, json_string, json_value};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventFilter {
    pub search: Option<String>,
    pub kind: Option<String>,
    pub channel: Option<String>,
    pub level: Option<String>,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

impl Storage {
    /// Idempotent by event_key. Returns true when a new row was inserted.
    pub fn insert_event(&self, event: &EventRecord) -> Result<bool> {
        let payload = json_string(&event.fields)?;
        let conn = self.conn.lock();
        let changed = conn
            .execute(
                "INSERT OR IGNORE INTO security_events (
                    event_key, timestamp, channel, provider, event_id, level, kind, summary, source,
                    entity_key, process_id, process_guid, image_path, user_name, remote_address,
                    remote_port, account, payload_json, confidence_note, ingested_at
                ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20)",
                params![
                    event.event_key,
                    to_db_time(event.timestamp),
                    event.channel,
                    event.provider,
                    event.event_id,
                    event.level,
                    event.kind,
                    event.summary,
                    event.source,
                    event.entity_key,
                    event.process_id,
                    event.process_guid,
                    event.image_path,
                    event.user,
                    event.remote_address,
                    event.remote_port,
                    event.account,
                    payload,
                    event.confidence_note,
                    to_db_time(now_utc()),
                ],
            )
            .map_err(db_error)?;
        Ok(changed > 0)
    }

    pub fn insert_fact(&self, fact: &Fact) -> Result<bool> {
        let mut event = fact.to_event();
        event.event_key = stable_key(&[
            "fact",
            &fact.kind,
            &fact.entity_key,
            &fact.timestamp.timestamp_millis().to_string(),
        ]);
        self.insert_event(&event)
    }

    pub fn list_events(&self, filter: &EventFilter) -> Result<Paged<EventRecord>> {
        let limit = filter.limit.clamp(1, 200);
        let offset = filter.offset.max(0);
        let pattern = filter
            .search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", value.replace(['%', '_'], "")));
        let kind = filter.kind.as_deref().filter(|value| !value.is_empty());
        let channel = filter.channel.as_deref().filter(|value| !value.is_empty());
        let level = filter.level.as_deref().filter(|value| !value.is_empty());
        let since = filter.since.map(to_db_time);
        let until = filter.until.map(to_db_time);

        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM security_events
                 WHERE (?1 IS NULL OR summary LIKE ?1 OR image_path LIKE ?1 OR remote_address LIKE ?1 OR user_name LIKE ?1)
                   AND (?2 IS NULL OR kind = ?2)
                   AND (?3 IS NULL OR channel = ?3)
                   AND (?4 IS NULL OR level = ?4)
                   AND (?5 IS NULL OR timestamp >= ?5)
                   AND (?6 IS NULL OR timestamp < ?6)",
                params![pattern, kind, channel, level, since, until],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut statement = conn
            .prepare(
                "SELECT event_key, timestamp, channel, provider, event_id, level, kind, summary,
                        source, entity_key, process_id, process_guid, image_path, user_name,
                        remote_address, remote_port, account, payload_json, confidence_note
                 FROM security_events
                 WHERE (?1 IS NULL OR summary LIKE ?1 OR image_path LIKE ?1 OR remote_address LIKE ?1 OR user_name LIKE ?1)
                   AND (?2 IS NULL OR kind = ?2)
                   AND (?3 IS NULL OR channel = ?3)
                   AND (?4 IS NULL OR level = ?4)
                   AND (?5 IS NULL OR timestamp >= ?5)
                   AND (?6 IS NULL OR timestamp < ?6)
                 ORDER BY timestamp DESC
                 LIMIT ?7 OFFSET ?8",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(
                params![pattern, kind, channel, level, since, until, limit, offset],
                map_event,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }

    pub fn recent_events(&self, limit: i64) -> Result<Vec<EventRecord>> {
        let filter = EventFilter {
            limit,
            offset: 0,
            ..Default::default()
        };
        Ok(self.list_events(&filter)?.items)
    }

    pub fn event_by_key(&self, event_key: &str) -> Result<Option<EventRecord>> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT event_key, timestamp, channel, provider, event_id, level, kind, summary,
                    source, entity_key, process_id, process_guid, image_path, user_name,
                    remote_address, remote_port, account, payload_json, confidence_note
             FROM security_events WHERE event_key = ?1",
            [event_key],
            map_event,
        )
        .optional()
        .map_err(db_error)
    }

    pub fn events_for_entity(
        &self,
        entity_key: &str,
        since: DateTime<Utc>,
        kinds: &[&str],
    ) -> Result<Vec<EventRecord>> {
        let conn = self.conn.lock();
        let kind_clause = if kinds.is_empty() {
            String::new()
        } else {
            let placeholders = std::iter::repeat_n("?", kinds.len())
                .collect::<Vec<_>>()
                .join(",");
            format!("AND kind IN ({placeholders})")
        };
        let sql = format!(
            "SELECT event_key, timestamp, channel, provider, event_id, level, kind, summary,
                    source, entity_key, process_id, process_guid, image_path, user_name,
                    remote_address, remote_port, account, payload_json, confidence_note
             FROM security_events
             WHERE entity_key = ?1 AND timestamp >= ?2 {kind_clause}
             ORDER BY timestamp ASC LIMIT 200"
        );
        let mut values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
        values.push(Box::new(entity_key.to_string()));
        values.push(Box::new(to_db_time(since)));
        for kind in kinds {
            values.push(Box::new((*kind).to_string()));
        }
        let mut statement = conn.prepare(&sql).map_err(db_error)?;
        let rows = statement
            .query_map(
                rusqlite::params_from_iter(values.iter().map(|value| value.as_ref())),
                map_event,
            )
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }

    pub fn count_events(&self, kind: &str, since: DateTime<Utc>) -> Result<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COUNT(*) FROM security_events WHERE kind = ?1 AND timestamp >= ?2",
            params![kind, to_db_time(since)],
            |row| row.get(0),
        )
        .map_err(db_error)
    }

    pub fn count_events_for_account(
        &self,
        kind: &str,
        account: &str,
        since: DateTime<Utc>,
    ) -> Result<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COUNT(*) FROM security_events
             WHERE kind = ?1 AND account = ?2 AND timestamp >= ?3",
            params![kind, account, to_db_time(since)],
            |row| row.get(0),
        )
        .map_err(db_error)
    }

    pub fn count_events_between(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COUNT(*) FROM security_events WHERE timestamp >= ?1 AND timestamp < ?2",
            params![to_db_time(from), to_db_time(to)],
            |row| row.get(0),
        )
        .map_err(db_error)
    }

    pub fn event_kinds(&self, limit: i64) -> Result<Vec<(String, i64)>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT kind, COUNT(*) FROM security_events GROUP BY kind
                 ORDER BY COUNT(*) DESC LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([limit.clamp(1, 100)], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }

    pub fn alerts_for_event(&self, event_key: &str) -> Result<Vec<(i64, String)>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT DISTINCT a.id, a.title FROM alerts a
                 JOIN alert_evidence e ON e.alert_id = a.id
                 WHERE e.ref_id = ?1 LIMIT 50",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([event_key], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }
}

fn map_event(row: &Row<'_>) -> rusqlite::Result<EventRecord> {
    let payload: String = row.get(17)?;
    let fields: BTreeMap<String, String> = json_value(&payload).unwrap_or_default();
    Ok(EventRecord {
        event_key: row.get(0)?,
        timestamp: parse_db_time(&row.get::<_, String>(1)?).unwrap_or_else(now_utc),
        channel: row.get(2)?,
        provider: row.get(3)?,
        event_id: row.get::<_, i64>(4)?.max(0) as u32,
        level: row.get(5)?,
        kind: row.get(6)?,
        summary: row.get(7)?,
        source: row.get(8)?,
        entity_key: row.get(9)?,
        process_id: row.get(10)?,
        process_guid: row.get(11)?,
        image_path: row.get(12)?,
        user: row.get(13)?,
        remote_address: row.get(14)?,
        remote_port: row.get(15)?,
        account: row.get(16)?,
        fields,
        confidence_note: row.get(18)?,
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
