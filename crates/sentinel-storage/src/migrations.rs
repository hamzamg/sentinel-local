use rusqlite::Connection;
use sentinel_core::{Result, SentinelError};

const MIGRATION_1: &str = include_str!("migrations/001_initial.sql");
const MIGRATION_2: &str = include_str!("migrations/002_signature_columns.sql");
const MIGRATION_3: &str = include_str!("migrations/003_coverage_actions.sql");
const MIGRATION_4: &str = include_str!("migrations/004_coverage_action_history.sql");

const MIGRATIONS: &[(i64, &str)] = &[
    (1, MIGRATION_1),
    (2, MIGRATION_2),
    (3, MIGRATION_3),
    (4, MIGRATION_4),
];

pub(crate) fn apply(conn: &mut Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);",
    )
    .map_err(crate::db_error)?;

    let current: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(crate::db_error)?;
    let latest = MIGRATIONS.last().map(|(version, _)| *version).unwrap_or(0);
    if current > latest {
        return Err(SentinelError::Database(format!(
            "database schema version {} is newer than this application",
            current
        )));
    }

    for (version, sql) in MIGRATIONS {
        if *version <= current {
            continue;
        }
        let transaction = conn.transaction().map_err(crate::db_error)?;
        transaction.execute_batch(sql).map_err(crate::db_error)?;
        transaction
            .execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                rusqlite::params![
                    version,
                    sentinel_core::time::to_db_time(sentinel_core::time::now_utc())
                ],
            )
            .map_err(crate::db_error)?;
        transaction.commit().map_err(crate::db_error)?;
    }
    Ok(())
}
