use chrono::{DateTime, Utc};
use rusqlite::params;
use sentinel_core::model::{Alert, Paged, ProcessInfo, SignatureInfo};
use sentinel_core::time::to_db_time;
use sentinel_core::{Result, SentinelError};

use super::{PROCESS_COLUMNS, map_process};
use crate::{Storage, db_error};

impl Storage {
    pub fn list_processes(
        &self,
        search: Option<&str>,
        scope: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Paged<ProcessInfo>> {
        let limit = limit.clamp(1, 200);
        let offset = offset.max(0);
        let search_pattern = search
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", value.replace(['%', '_'], "")));
        let scope_filter = scope.filter(|value| !value.is_empty());

        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM process_observations
                     WHERE (?1 IS NULL OR name LIKE ?1 OR image_path LIKE ?1 OR user_name LIKE ?1)
                       AND (?2 IS NULL OR path_scope = ?2)",
                params![search_pattern, scope_filter],
                |row| row.get(0),
            )
            .map_err(db_error)?;

        let sql = format!(
            "SELECT {PROCESS_COLUMNS} FROM process_observations
                 WHERE (?1 IS NULL OR name LIKE ?1 OR image_path LIKE ?1 OR user_name LIKE ?1)
                   AND (?2 IS NULL OR path_scope = ?2)
                 ORDER BY name COLLATE NOCASE, pid
                 LIMIT ?3 OFFSET ?4"
        );
        let mut statement = conn.prepare(&sql).map_err(db_error)?;
        let rows = statement
            .query_map(
                params![search_pattern, scope_filter, limit, offset],
                map_process,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }

    pub fn process_known(&self, identity: &str) -> Result<bool> {
        let conn = self.conn.lock();
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM process_observations WHERE identity = ?1",
                [identity],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        Ok(count > 0)
    }

    pub fn get_process(&self, identity: &str) -> Result<ProcessInfo> {
        let conn = self.conn.lock();
        let sql = format!("SELECT {PROCESS_COLUMNS} FROM process_observations WHERE identity = ?1");
        conn.query_row(&sql, [identity], map_process)
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => {
                    SentinelError::NotFound(format!("process {identity}"))
                }
                other => db_error(other),
            })
    }

    pub fn set_process_hash(&self, identity: &str, sha256: &str) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE process_observations SET sha256 = ?2 WHERE identity = ?1",
            params![identity, sha256],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn set_process_signature(&self, identity: &str, signature: &SignatureInfo) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "UPDATE process_observations SET signature_status = ?2, signer = ?3,
                    signature_checked_at = ?4, signature_error = ?5 WHERE identity = ?1",
            params![
                identity,
                signature.status.as_str(),
                signature.signer,
                signature.checked_at.map(to_db_time),
                signature.error
            ],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn process_network(
        &self,
        pid: u32,
        limit: i64,
    ) -> Result<Vec<sentinel_core::model::NetworkConnection>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT identity, pid, process_name, image_path, protocol, local_address,
                            local_port, remote_address, remote_port, state, path_scope, is_external,
                            first_seen, last_seen, session_count
                     FROM network_connections WHERE pid = ?1
                     ORDER BY last_seen DESC LIMIT ?2",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(
                params![pid, limit.clamp(1, 500)],
                crate::network::map_network,
            )
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }

    pub fn process_alerts(&self, entity_key: &str) -> Result<Vec<Alert>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT id FROM alerts WHERE entity_key = ?1 ORDER BY last_seen DESC LIMIT 100",
            )
            .map_err(db_error)?;
        let ids = statement
            .query_map([entity_key], |row| row.get::<_, i64>(0))
            .map_err(db_error)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        drop(statement);
        drop(conn);
        ids.into_iter().map(|id| self.get_alert(id)).collect()
    }

    pub fn alert_counts_by_severity(
        &self,
        open_only: bool,
    ) -> Result<sentinel_core::model::SeverityCounts> {
        let conn = self.conn.lock();
        let mut counts = sentinel_core::model::SeverityCounts::default();
        let mut statement = conn
            .prepare(
                "SELECT severity, COUNT(*) FROM alerts
                     WHERE (?1 = 0 OR status IN ('new','acknowledged','investigating'))
                     GROUP BY severity",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([i64::from(open_only)], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .map_err(db_error)?;
        for row in rows {
            let (severity, count) = row.map_err(db_error)?;
            match severity.as_str() {
                "informational" => counts.informational = count,
                "low" => counts.low = count,
                "medium" => counts.medium = count,
                "high" => counts.high = count,
                "critical" => counts.critical = count,
                _ => {}
            }
        }
        Ok(counts)
    }

    pub fn count_open_alerts_for_rule(&self, rule_id: &str, since: DateTime<Utc>) -> Result<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COUNT(*) FROM alerts WHERE rule_id = ?1 AND first_seen >= ?2",
            params![rule_id, to_db_time(since)],
            |row| row.get(0),
        )
        .map_err(db_error)
    }

    pub fn alert_status_counts(&self) -> Result<Vec<(String, i64)>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare("SELECT status, COUNT(*) FROM alerts GROUP BY status")
            .map_err(db_error)?;
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }

    pub fn alerts_for_entity(&self, entity_key: &str) -> Result<Vec<(i64, String, String)>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT id, title, severity FROM alerts WHERE entity_key = ?1
                     ORDER BY last_seen DESC LIMIT 50",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([entity_key], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }
}
