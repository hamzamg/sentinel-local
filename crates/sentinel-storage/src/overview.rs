use chrono::Duration;
use rusqlite::params;
use sentinel_core::Result;
use sentinel_core::model::{DefenderStatus, FirewallProfile, Overview, SystemStatus};
use sentinel_core::time::{now_utc, to_db_time};

use crate::{Storage, db_error};

/// Serialized checkpoint row: source, checkpoint, gap count, last gap detail.
pub type CheckpointSummary = (String, Option<String>, i64, Option<String>);

impl Storage {
    pub fn overview(&self) -> Result<Overview> {
        let settings = self.get_settings()?;
        let system: Option<SystemStatus> = self.get_latest_snapshot("system")?;
        let defender: Option<DefenderStatus> = self.get_latest_snapshot("defender")?;
        let firewalls: Vec<FirewallProfile> =
            self.get_latest_snapshot("firewall")?.unwrap_or_default();
        let health = self.list_health()?;
        let baseline = self.baseline_summary()?;
        let alerts = self.alert_counts()?;
        let recent_events = self.recent_events(12)?;
        let gap_count = self.total_gap_count()?;
        let dropped_events = self.total_dropped_events()?;

        let recent_cutoff = to_db_time(now_utc() - Duration::seconds(300));
        let conn = self.conn.lock();
        let process_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM process_observations WHERE last_seen >= ?1",
                [&recent_cutoff],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let (connection_count, listening_count): (i64, i64) = conn
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(CASE WHEN state = 'Listen' THEN 1 ELSE 0 END), 0)
                 FROM network_connections WHERE last_seen >= ?1",
                [&recent_cutoff],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(db_error)?;
        let service_count = count_table(&conn, "service_snapshots")?;
        let startup_count = count_table(&conn, "startup_entries")?;
        let task_count = count_table(&conn, "scheduled_task_snapshots")?;
        let driver_count = count_table(&conn, "driver_observations")?;
        let (new_services, new_startup_entries, new_tasks, new_drivers) = conn
            .query_row(
                "SELECT
                    (SELECT COUNT(*) FROM service_snapshots WHERE present=1 AND is_new=1),
                    (SELECT COUNT(*) FROM startup_entries WHERE present=1 AND is_new=1),
                    (SELECT COUNT(*) FROM scheduled_task_snapshots WHERE present=1 AND is_new=1),
                    (SELECT COUNT(*) FROM driver_observations WHERE present=1 AND is_new=1)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(db_error)?;

        Ok(Overview {
            monitoring_enabled: settings.monitoring_enabled,
            collected_at: now_utc(),
            system: system.clone(),
            defender,
            firewalls,
            health,
            process_count,
            connection_count,
            listening_count,
            service_count,
            startup_count,
            task_count,
            driver_count,
            new_services,
            new_startup_entries,
            new_tasks,
            new_drivers,
            alerts,
            baseline,
            recent_events,
            sysmon_present: system.map(|value| value.sysmon_present).unwrap_or(false),
            event_gap_count: gap_count,
            dropped_events,
        })
    }

    pub fn current_counts(&self) -> Result<(i64, i64, i64, i64, i64, i64)> {
        let recent_cutoff = to_db_time(now_utc() - Duration::seconds(300));
        let conn = self.conn.lock();
        let processes: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM process_observations WHERE last_seen >= ?1",
                [&recent_cutoff],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let connections: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM network_connections WHERE last_seen >= ?1",
                [&recent_cutoff],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        Ok((
            processes,
            connections,
            count_table(&conn, "service_snapshots")?,
            count_table(&conn, "startup_entries")?,
            count_table(&conn, "scheduled_task_snapshots")?,
            count_table(&conn, "driver_observations")?,
        ))
    }

    pub fn checkpoint_summary(&self) -> Result<Vec<CheckpointSummary>> {
        let conn = self.conn.lock();
        let mut statement = conn
            .prepare(
                "SELECT source, checkpoint, gap_count, last_gap_detail
                 FROM collection_checkpoints ORDER BY source",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .map_err(db_error)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)
    }

    pub fn require_monitoring_enabled(&self) -> Result<bool> {
        Ok(self.get_settings()?.monitoring_enabled)
    }

    pub fn count_processes_since(&self, from: chrono::DateTime<chrono::Utc>) -> Result<i64> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COUNT(*) FROM process_observations WHERE first_seen >= ?1",
            params![to_db_time(from)],
            |row| row.get(0),
        )
        .map_err(db_error)
    }
}

fn count_table(conn: &rusqlite::Connection, table: &str) -> Result<i64> {
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE present = 1");
    conn.query_row(&sql, [], |row| row.get(0)).map_err(db_error)
}
