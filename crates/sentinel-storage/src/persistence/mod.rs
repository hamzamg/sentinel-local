#![allow(unused_imports)]

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use rusqlite::{Connection, Row, params};
use sentinel_core::model::{
    DriverInfo, Fact, Paged, ScheduledTaskInfo, ServiceInfo, SignatureInfo, SignatureStatus,
    StartupEntry,
};
use sentinel_core::paths::{PathScope, classify_path};
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};
use sentinel_core::util::{entity_key_for_image, stable_key, truncate_chars};
use sentinel_core::{Result, SentinelError};

use crate::{Storage, content_hash, db_error, json_string, json_value};

mod counts;
mod drivers;
mod services;
mod snapshots;
mod startup;
mod tasks;

pub(crate) fn list_params(
    search: Option<&str>,
    limit: i64,
    offset: i64,
) -> (i64, i64, Option<String>) {
    let pattern = search
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{}%", value.replace(['%', '_'], "")));
    (limit.clamp(1, 200), offset.max(0), pattern)
}

pub(crate) fn mark_absent(
    conn: &Connection,
    table: &str,
    key_column: &str,
    present_keys: &[&str],
    _now: &str,
) -> Result<()> {
    if present_keys.is_empty() {
        let sql = format!("UPDATE {table} SET present = 0");
        conn.execute(&sql, []).map_err(db_error)?;
        return Ok(());
    }
    let placeholders = std::iter::repeat_n("?", present_keys.len())
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!("UPDATE {table} SET present = 0 WHERE {key_column} NOT IN ({placeholders})");
    conn.execute(
        &sql,
        rusqlite::params_from_iter(present_keys.iter().copied()),
    )
    .map_err(db_error)?;
    Ok(())
}

pub(crate) fn signature_status(value: &str) -> SignatureStatus {
    SignatureStatus::from_str_lossy(value)
}

pub(crate) fn signature_info(status: SignatureStatus, signer: Option<String>) -> SignatureInfo {
    SignatureInfo {
        status,
        signer,
        checked_at: None,
        error: None,
    }
}

pub(crate) fn not_found(error: rusqlite::Error, kind: &str, key: &str) -> SentinelError {
    match error {
        rusqlite::Error::QueryReturnedNoRows => SentinelError::NotFound(format!("{kind} {key}")),
        other => db_error(other),
    }
}

pub(crate) trait OptionalRow<T> {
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
