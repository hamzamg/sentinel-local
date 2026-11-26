use rusqlite::{Connection, params};
use sentinel_core::Result;

use crate::{db_error, json_string};

pub(super) fn insert_process_items(conn: &Connection, baseline_id: i64, now: &str) -> Result<()> {
    let mut statement = conn
        .prepare(
            "SELECT name, image_path, user_name, first_seen, last_seen
             FROM process_observations ORDER BY name",
        )
        .map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(db_error)?;
    for row in rows {
        let (name, path, user, first_seen, last_seen) = row.map_err(db_error)?;
        let key = crate::processes::process_baseline_key(&name, path.as_deref());
        let details = json_string(&serde_json::json!({
            "imagePath": path,
            "user": user,
        }))?;
        conn.execute(
            "INSERT OR IGNORE INTO baseline_items
                (baseline_id, item_type, item_key, display_name, details_json, state, first_seen, last_seen)
             VALUES (?1, 'process', ?2, ?3, ?4, 'unreviewed', ?5, ?6)",
            params![baseline_id, key, name, details, first_seen, last_seen.max(now.to_string())],
        )
        .map_err(db_error)?;
    }
    Ok(())
}

pub(super) fn insert_entity_items(
    conn: &Connection,
    baseline_id: i64,
    item_type: &str,
    sql: &str,
) -> Result<()> {
    let mut statement = conn.prepare(sql).map_err(db_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(db_error)?;
    for row in rows {
        let (key, display, path_or_actions, extra, last_seen) = row.map_err(db_error)?;
        let details = json_string(&serde_json::json!({
            "path": path_or_actions,
            "context": extra,
        }))?;
        conn.execute(
            "INSERT OR IGNORE INTO baseline_items
                (baseline_id, item_type, item_key, display_name, details_json, state, first_seen, last_seen)
             VALUES (?1, ?2, ?3, ?4, ?5, 'unreviewed', ?6, ?6)",
            params![baseline_id, item_type, key, display, details, last_seen],
        )
        .map_err(db_error)?;
    }
    Ok(())
}
