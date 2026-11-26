use rusqlite::{Row, params};
use sentinel_core::Result;
use sentinel_core::model::{Fact, ProcessInfo, SignatureInfo, SignatureStatus};
use sentinel_core::paths::PathScope;
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};
use sentinel_core::util::{entity_key_for_image, process_identity};

use crate::{Storage, db_error};

mod queries;

const PROCESS_COLUMNS: &str = "identity, pid, parent_pid, name, image_path, user_name, session_id, \
    creation_time, command_line, signature_status, signer, signature_checked_at, signature_error, \
    sha256, path_scope, first_seen, last_seen, is_new";

impl Storage {
    /// Insert a process observation or refresh last_seen. Returns a fact only
    /// for a newly observed identity when `emit_fact` is true.
    pub fn upsert_process(
        &self,
        process: &ProcessInfo,
        boot_id: &str,
        emit_fact: bool,
    ) -> Result<Option<Fact>> {
        let identity = if process.identity.is_empty() {
            process_identity(boot_id, process.pid, process.creation_time)
        } else {
            process.identity.clone()
        };
        let now = process.last_seen;
        let conn = self.conn.lock();
        let existing: Option<(String, String)> = conn
            .query_row(
                "SELECT first_seen, last_seen FROM process_observations WHERE identity = ?1",
                [&identity],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(db_error)?;

        let baseline_known = self.baseline_contains_locked(
            &conn,
            "process",
            &process_baseline_key(&process.name, process.image_path.as_deref()),
        )?;
        let baseline_exists = self.baseline_exists_locked(&conn)?;
        let is_new = baseline_exists && !baseline_known;

        if existing.is_none() {
            conn.execute(
                "INSERT INTO process_observations (
                    identity, boot_id, pid, parent_pid, name, image_path, user_name, session_id,
                    creation_time, command_line, signature_status, signer, signature_checked_at,
                    signature_error, sha256, path_scope, first_seen, last_seen, is_new
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
                params![
                    identity,
                    boot_id,
                    process.pid,
                    process.parent_pid,
                    process.name,
                    process.image_path,
                    process.user,
                    process.session_id,
                    process.creation_time.map(to_db_time),
                    process.command_line,
                    process.signature.status.as_str(),
                    process.signature.signer,
                    process.signature.checked_at.map(to_db_time),
                    process.signature.error,
                    process.sha256,
                    process.path_scope.as_str(),
                    to_db_time(process.first_seen),
                    to_db_time(now),
                    i64::from(is_new),
                ],
            )
            .map_err(db_error)?;

            if let Some(parent_pid) = process.parent_pid {
                let parent: Option<String> = conn
                    .query_row(
                        "SELECT identity FROM process_observations
                         WHERE boot_id = ?1 AND pid = ?2 AND identity != ?3
                         ORDER BY creation_time DESC LIMIT 1",
                        params![boot_id, parent_pid, identity],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(db_error)?;
                if let Some(parent_identity) = parent {
                    conn.execute(
                        "INSERT OR IGNORE INTO process_relationships (parent_identity, child_identity, observed_at)
                         VALUES (?1, ?2, ?3)",
                        params![parent_identity, identity, to_db_time(now)],
                    )
                    .map_err(db_error)?;
                }
            }
        } else {
            conn.execute(
                "UPDATE process_observations SET
                    last_seen = ?2, parent_pid = ?3, user_name = ?4, session_id = ?5,
                    command_line = COALESCE(?6, command_line), signature_status = ?7,
                    signer = ?8, signature_checked_at = ?9, signature_error = ?10,
                    sha256 = COALESCE(?11, sha256), path_scope = ?12
                 WHERE identity = ?1",
                params![
                    identity,
                    to_db_time(now),
                    process.parent_pid,
                    process.user,
                    process.session_id,
                    process.command_line,
                    process.signature.status.as_str(),
                    process.signature.signer,
                    process.signature.checked_at.map(to_db_time),
                    process.signature.error,
                    process.sha256,
                    process.path_scope.as_str(),
                ],
            )
            .map_err(db_error)?;
        }

        if !emit_fact || existing.is_some() {
            return Ok(None);
        }

        let entity_key = entity_key_for_image(process.image_path.as_deref(), &identity);
        let mut fact = Fact::new("process_created", entity_key, process.name.clone());
        fact.timestamp = now;
        fact.process_id = Some(process.pid);
        fact.image_path = process.image_path.clone();
        fact.signature_status = process.signature.status;
        fact.user = process.user.clone();
        fact.path_scope = process.path_scope;
        fact.command_line = process.command_line.clone();
        fact.source = "process".to_string();
        fact.details.insert("identity".into(), identity.clone());
        fact.details.insert(
            "parent_pid".into(),
            process.parent_pid.unwrap_or_default().to_string(),
        );
        fact.details
            .insert("signature".into(), process.signature.status.as_str().into());
        fact.details
            .insert("scope".into(), process.path_scope.as_str().into());
        fact.details
            .insert("baseline_new".into(), is_new.to_string());
        if let Some(hash) = &process.sha256 {
            fact.details.insert("sha256".into(), hash.clone());
        }
        if let Some(signer) = &process.signature.signer {
            fact.details.insert("signer".into(), signer.clone());
        }
        Ok(Some(fact))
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

pub(crate) fn process_baseline_key(name: &str, image_path: Option<&str>) -> String {
    let path = image_path
        .map(sentinel_core::paths::normalize_path)
        .unwrap_or_default();
    format!("{}|{}", name.to_ascii_lowercase(), path)
}

fn map_process(row: &Row<'_>) -> rusqlite::Result<ProcessInfo> {
    let creation: Option<String> = row.get(7)?;
    let checked: Option<String> = row.get(11)?;
    let signature_status: String = row.get(9)?;
    let path_scope: String = row.get(14)?;
    Ok(ProcessInfo {
        identity: row.get(0)?,
        pid: row.get(1)?,
        parent_pid: row.get(2)?,
        name: row.get(3)?,
        image_path: row.get(4)?,
        user: row.get(5)?,
        session_id: row.get(6)?,
        creation_time: creation.as_deref().and_then(parse_db_time),
        command_line: row.get(8)?,
        signature: SignatureInfo {
            status: SignatureStatus::from_str_lossy(&signature_status),
            signer: row.get(10)?,
            checked_at: checked.as_deref().and_then(parse_db_time),
            error: row.get(12)?,
        },
        sha256: row.get(13)?,
        path_scope: PathScope::from_str_lossy(&path_scope),
        first_seen: parse_db_time(&row.get::<_, String>(15)?).unwrap_or_else(now_utc),
        last_seen: parse_db_time(&row.get::<_, String>(16)?).unwrap_or_else(now_utc),
        is_new: row.get::<_, i64>(17)? != 0,
    })
}
