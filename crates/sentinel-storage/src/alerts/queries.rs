use chrono::{DateTime, Utc};
use rusqlite::params;
use sentinel_core::Result;
use sentinel_core::model::{Alert, Paged, SeverityCounts};
use sentinel_core::time::to_db_time;

use super::{AlertFilter, map_alert};
use crate::{Storage, db_error};

impl Storage {
    pub fn list_alerts(&self, filter: &AlertFilter) -> Result<Paged<Alert>> {
        let limit = filter.limit.clamp(1, 200);
        let offset = filter.offset.max(0);
        let pattern = filter
            .search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", value.replace(['%', '_'], "")));
        let severity = filter.severity.as_deref().filter(|value| !value.is_empty());
        let status = filter.status.as_deref().filter(|value| !value.is_empty());
        let rule = filter.rule_id.as_deref().filter(|value| !value.is_empty());
        let since = filter.since.map(to_db_time);

        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM alerts
                     WHERE (?1 IS NULL OR severity = ?1)
                       AND (?2 IS NULL OR status = ?2)
                       AND (?3 IS NULL OR rule_id = ?3)
                       AND (?4 IS NULL OR title LIKE ?4 OR summary LIKE ?4 OR rule_name LIKE ?4)
                       AND (?5 IS NULL OR first_seen >= ?5)",
                params![severity, status, rule, pattern, since],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut statement = conn
                .prepare(
                    "SELECT id, dedup_key, rule_id, rule_version, rule_name, title, severity, confidence,
                            score, status, summary, why_flagged, false_positive_notes,
                            investigation_steps_json, mitre_attack_json, entity_key, first_seen,
                            last_seen, evidence_count, notes, score_contributions_json, created_at,
                            updated_at
                     FROM alerts
                     WHERE (?1 IS NULL OR severity = ?1)
                       AND (?2 IS NULL OR status = ?2)
                       AND (?3 IS NULL OR rule_id = ?3)
                       AND (?4 IS NULL OR title LIKE ?4 OR summary LIKE ?4 OR rule_name LIKE ?4)
                       AND (?5 IS NULL OR first_seen >= ?5)
                     ORDER BY CASE severity WHEN 'critical' THEN 0 WHEN 'high' THEN 1
                             WHEN 'medium' THEN 2 WHEN 'low' THEN 3 ELSE 4 END,
                             last_seen DESC
                     LIMIT ?6 OFFSET ?7",
                )
                .map_err(db_error)?;
        let rows = statement
            .query_map(
                params![severity, status, rule, pattern, since, limit, offset],
                map_alert,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }
    pub fn open_alerts(&self, limit: i64) -> Result<Vec<Alert>> {
        let filter = AlertFilter {
            status: None,
            limit,
            ..Default::default()
        };
        let mut alerts = self.list_alerts(&filter)?.items;
        alerts.retain(|alert| alert.status.is_open());
        for alert in &mut alerts {
            if let Ok(full) = self.get_alert(alert.id) {
                *alert = full;
            }
        }
        Ok(alerts)
    }
    pub fn alert_counts(&self) -> Result<SeverityCounts> {
        let conn = self.conn.lock();
        let mut counts = SeverityCounts::default();
        let mut statement = conn
                .prepare("SELECT severity, COUNT(*) FROM alerts WHERE status IN ('new','acknowledged','investigating') GROUP BY severity")
                .map_err(db_error)?;
        let rows = statement
            .query_map([], |row| {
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
    pub fn count_alerts_between(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COUNT(*) FROM alerts WHERE first_seen >= ?1 AND first_seen < ?2",
            params![to_db_time(from), to_db_time(to)],
            |row| row.get(0),
        )
        .map_err(db_error)
    }
    pub fn alerts_between(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<Vec<Alert>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT id FROM alerts WHERE last_seen >= ?1 AND first_seen < ?2
                     ORDER BY last_seen DESC LIMIT 500",
            )
            .map_err(db_error)?;
        let ids = statement
            .query_map(params![to_db_time(from), to_db_time(to)], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(db_error)?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        drop(statement);
        drop(conn);
        ids.into_iter().map(|id| self.get_alert(id)).collect()
    }
    pub fn alerts_by_rule(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<(String, i64)>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT rule_name, COUNT(*) FROM alerts WHERE first_seen >= ?1 AND first_seen < ?2
                     GROUP BY rule_name ORDER BY COUNT(*) DESC LIMIT 20",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(params![to_db_time(from), to_db_time(to)], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }
}
