use std::path::Path;

use chrono::{DateTime, Utc};
use rusqlite::params;
use sentinel_core::model::{
    Alert, BaselineSummary, DefenderStatus, FirewallProfile, ReportEntry, SeverityCounts,
    SourceHealth, SystemStatus,
};
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};
use sentinel_core::{Result, SentinelError};
use serde::Serialize;

use crate::{Storage, db_error};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportData {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub generated_at: DateTime<Utc>,
    pub processes_observed: i64,
    pub events_observed: i64,
    pub connections_observed: i64,
    pub alerts: Vec<Alert>,
    pub alert_counts: SeverityCounts,
    pub new_services: i64,
    pub new_tasks: i64,
    pub new_startup: i64,
    pub new_drivers: i64,
    pub total_services: i64,
    pub total_tasks: i64,
    pub total_startup: i64,
    pub total_drivers: i64,
    pub health: Vec<SourceHealth>,
    pub defender: Option<DefenderStatus>,
    pub firewalls: Vec<FirewallProfile>,
    pub system: Option<SystemStatus>,
    pub gaps: i64,
    pub dropped_events: i64,
    pub top_rules: Vec<(String, i64)>,
    pub baseline: Option<BaselineSummary>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PruneSummary {
    pub retention_days: u32,
    pub cutoff: String,
    pub process_rows_deleted: i64,
    pub network_rows_deleted: i64,
    pub event_rows_deleted: i64,
    pub closed_alert_rows_deleted: i64,
    pub audit_rows_deleted: i64,
    pub skipped_open_alert_entity_pruning: bool,
    pub open_alerts_preserved: i64,
}

impl Storage {
    pub fn report_data(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<ReportData> {
        let conn = self.conn.lock();
        let processes_observed: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM process_observations WHERE first_seen >= ?1 AND first_seen < ?2",
                params![to_db_time(from), to_db_time(to)],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let events_observed: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM security_events WHERE timestamp >= ?1 AND timestamp < ?2",
                params![to_db_time(from), to_db_time(to)],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let connections_observed: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM network_connections WHERE first_seen >= ?1 AND first_seen < ?2",
                params![to_db_time(from), to_db_time(to)],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let new_services: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM service_snapshots WHERE present = 1 AND is_new = 1 AND first_seen >= ?1 AND first_seen < ?2",
                params![to_db_time(from), to_db_time(to)],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let new_tasks: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM scheduled_task_snapshots WHERE present = 1 AND is_new = 1 AND first_seen >= ?1 AND first_seen < ?2",
                params![to_db_time(from), to_db_time(to)],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let new_startup: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM startup_entries WHERE present = 1 AND is_new = 1 AND first_seen >= ?1 AND first_seen < ?2",
                params![to_db_time(from), to_db_time(to)],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let new_drivers: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM driver_observations WHERE present = 1 AND is_new = 1 AND first_seen >= ?1 AND first_seen < ?2",
                params![to_db_time(from), to_db_time(to)],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let totals: (i64, i64, i64, i64) = conn
            .query_row(
                "SELECT
                    (SELECT COUNT(*) FROM service_snapshots WHERE present=1),
                    (SELECT COUNT(*) FROM scheduled_task_snapshots WHERE present=1),
                    (SELECT COUNT(*) FROM startup_entries WHERE present=1),
                    (SELECT COUNT(*) FROM driver_observations WHERE present=1)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(db_error)?;
        let alert_counts_row = conn
            .query_row(
                "SELECT
                    COALESCE(SUM(CASE WHEN severity='informational' THEN 1 ELSE 0 END),0),
                    COALESCE(SUM(CASE WHEN severity='low' THEN 1 ELSE 0 END),0),
                    COALESCE(SUM(CASE WHEN severity='medium' THEN 1 ELSE 0 END),0),
                    COALESCE(SUM(CASE WHEN severity='high' THEN 1 ELSE 0 END),0),
                    COALESCE(SUM(CASE WHEN severity='critical' THEN 1 ELSE 0 END),0)
                 FROM alerts WHERE first_seen >= ?1 AND first_seen < ?2",
                params![to_db_time(from), to_db_time(to)],
                |row| {
                    Ok(SeverityCounts {
                        informational: row.get(0)?,
                        low: row.get(1)?,
                        medium: row.get(2)?,
                        high: row.get(3)?,
                        critical: row.get(4)?,
                    })
                },
            )
            .map_err(db_error)?;
        drop(conn);

        let alerts = self.alerts_between(from, to)?;
        let health = self.list_health()?;
        let defender: Option<DefenderStatus> = self.get_latest_snapshot("defender")?;
        let firewalls: Vec<FirewallProfile> =
            self.get_latest_snapshot("firewall")?.unwrap_or_default();
        let system: Option<SystemStatus> = self.get_latest_snapshot("system")?;
        let gaps = self.total_gap_count()?;
        let dropped_events = self.total_dropped_events()?;
        let top_rules = self.alerts_by_rule(from, to)?;
        let baseline = self.baseline_summary()?;

        Ok(ReportData {
            from,
            to,
            generated_at: now_utc(),
            processes_observed,
            events_observed,
            connections_observed,
            alerts,
            alert_counts: alert_counts_row,
            new_services,
            new_tasks,
            new_startup,
            new_drivers,
            total_services: totals.0,
            total_tasks: totals.1,
            total_startup: totals.2,
            total_drivers: totals.3,
            health,
            defender,
            firewalls,
            system,
            gaps,
            dropped_events,
            top_rules,
            baseline,
        })
    }

    /// Conservative retention: while any alert is open, process/network entity
    /// pruning is skipped. Events referenced by open alerts are always kept.
    pub fn prune(&self, retention_days: u32, actor: &str) -> Result<PruneSummary> {
        let retention_days = retention_days.clamp(1, 3650);
        let cutoff_dt = now_utc() - chrono::Duration::days(i64::from(retention_days));
        let cutoff = to_db_time(cutoff_dt);
        let conn = self.conn.lock();
        let open_alerts: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM alerts WHERE status IN ('new','acknowledged','investigating')",
                [],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut summary = PruneSummary {
            retention_days,
            cutoff: cutoff.clone(),
            skipped_open_alert_entity_pruning: open_alerts > 0,
            open_alerts_preserved: open_alerts,
            ..Default::default()
        };

        if open_alerts == 0 {
            summary.process_rows_deleted = conn
                .execute(
                    "DELETE FROM process_observations WHERE last_seen < ?1",
                    [&cutoff],
                )
                .map_err(db_error)? as i64;
            summary.network_rows_deleted = conn
                .execute(
                    "DELETE FROM network_connections WHERE last_seen < ?1",
                    [&cutoff],
                )
                .map_err(db_error)? as i64;
        }

        summary.event_rows_deleted = conn
            .execute(
                "DELETE FROM security_events WHERE timestamp < ?1
                 AND event_key NOT IN (
                    SELECT e.ref_id FROM alert_evidence e
                    JOIN alerts a ON a.id = e.alert_id
                    WHERE a.status IN ('new','acknowledged','investigating')
                      AND e.ref_id IS NOT NULL
                 )",
                [&cutoff],
            )
            .map_err(db_error)? as i64;

        summary.closed_alert_rows_deleted = conn
            .execute(
                "DELETE FROM alerts WHERE status IN ('resolved','false_positive') AND last_seen < ?1",
                [&cutoff],
            )
            .map_err(db_error)? as i64;

        let audit_cutoff = to_db_time(now_utc() - chrono::Duration::days(365));
        summary.audit_rows_deleted = conn
            .execute(
                "DELETE FROM audit_log WHERE timestamp < ?1",
                [&audit_cutoff],
            )
            .map_err(db_error)? as i64;

        conn.execute(
            "INSERT INTO audit_log (timestamp, actor, action, detail) VALUES (?1, ?2, 'retention.prune', ?3)",
            params![to_db_time(now_utc()), actor, serde_json::to_string(&summary)?],
        )
        .map_err(db_error)?;
        Ok(summary)
    }

    pub fn backup_to(&self, path: &Path) -> Result<u64> {
        if path.exists() {
            return Err(SentinelError::Validation(
                "backup destination already exists".into(),
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = self.conn.lock();
        let destination = path.to_string_lossy().to_string();
        conn.execute("VACUUM INTO ?1", [destination])
            .map_err(db_error)?;
        let size = std::fs::metadata(path)?.len();
        conn.execute(
            "INSERT INTO audit_log (timestamp, actor, action, detail) VALUES (?1, 'system', 'backup.create', ?2)",
            params![to_db_time(now_utc()), path.display().to_string()],
        )
        .map_err(db_error)?;
        Ok(size)
    }

    pub fn record_report_run(&self, kind: &str, period: &str, path: &str) -> Result<()> {
        let conn = self.conn.lock();
        conn.execute(
            "INSERT INTO report_runs (kind, period, path, generated_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(kind, period) DO UPDATE SET path=excluded.path, generated_at=excluded.generated_at",
            params![kind, period, path, to_db_time(now_utc())],
        )
        .map_err(db_error)?;
        Ok(())
    }

    pub fn report_runs(&self, limit: i64) -> Result<Vec<ReportEntry>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT kind, period, path, generated_at FROM report_runs
                 ORDER BY generated_at DESC LIMIT ?1",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([limit.clamp(1, 500)], |row| {
                let generated: String = row.get(3)?;
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    generated,
                ))
            })
            .map_err(db_error)?;
        let mut entries = Vec::new();
        for row in rows {
            let (kind, period, path, generated) = row.map_err(db_error)?;
            let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
            entries.push(ReportEntry {
                title: format!("{kind} {period}"),
                kind,
                period,
                path,
                generated_at: parse_db_time(&generated).unwrap_or_else(now_utc),
                size_bytes: size,
            });
        }
        Ok(entries)
    }

    pub fn has_report_run(&self, kind: &str, period: &str) -> Result<bool> {
        let conn = self.conn.lock();
        let count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM report_runs WHERE kind = ?1 AND period = ?2",
                params![kind, period],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        Ok(count > 0)
    }
}
