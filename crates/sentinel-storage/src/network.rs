use rusqlite::{Row, params};
use sentinel_core::Result;
use sentinel_core::model::{Fact, NetworkConnection, Paged, Protocol};
use sentinel_core::paths::{PathScope, classify_path, is_external_address};
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};
use sentinel_core::util::{entity_key_for_image, network_identity, stable_key};

use crate::{Storage, db_error};

const NETWORK_COLUMNS: &str = "identity, pid, process_name, image_path, protocol, local_address, \
    local_port, remote_address, remote_port, state, path_scope, is_external, first_seen, last_seen, \
    session_count";

impl Storage {
    /// Refresh a network endpoint observation. A new session is counted when
    /// the endpoint disappears for at least 60 seconds and reappears.
    pub fn upsert_network(
        &self,
        connection: &NetworkConnection,
        boot_id: &str,
        emit_fact: bool,
    ) -> Result<Option<Fact>> {
        let identity = if connection.identity.is_empty() {
            network_identity(
                boot_id,
                connection.pid,
                connection.protocol.as_str(),
                &connection.local_address,
                connection.local_port,
                connection.remote_address.as_deref(),
                connection.remote_port,
            )
        } else {
            connection.identity.clone()
        };

        let now = connection.last_seen;
        let external = connection
            .remote_address
            .as_deref()
            .map(is_external_address)
            .unwrap_or(false);
        let scope = connection
            .image_path
            .as_deref()
            .map(classify_path)
            .unwrap_or(PathScope::Other);

        let conn = self.conn.lock();
        let existing: Option<(String, String, i64)> = conn
            .query_row(
                "SELECT first_seen, last_seen, session_count FROM network_connections WHERE identity = ?1",
                [&identity],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(db_error)?;

        let mut repeated = false;
        let mut new_count = 1i64;
        let was_existing = existing.is_some();
        if let Some((first_seen, last_seen, session_count)) = existing {
            let gap = parse_db_time(&last_seen)
                .map(|value| (now - value).num_seconds())
                .unwrap_or(0);
            new_count = if gap > 60 {
                session_count + 1
            } else {
                session_count
            };
            repeated = new_count == 5 && session_count < 5;
            conn.execute(
                "UPDATE network_connections SET
                    process_name = ?2, image_path = ?3, state = ?4, path_scope = ?5,
                    is_external = ?6, last_seen = ?7, session_count = ?8
                 WHERE identity = ?1",
                params![
                    identity,
                    connection.process_name,
                    connection.image_path,
                    connection.state,
                    scope.as_str(),
                    i64::from(external),
                    to_db_time(now),
                    new_count,
                ],
            )
            .map_err(db_error)?;
            let _ = first_seen;
        } else {
            conn.execute(
                "INSERT INTO network_connections (
                    identity, boot_id, pid, process_name, image_path, protocol, local_address,
                    local_port, remote_address, remote_port, state, path_scope, is_external,
                    first_seen, last_seen, session_count
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, 1)",
                params![
                    identity,
                    boot_id,
                    connection.pid,
                    connection.process_name,
                    connection.image_path,
                    connection.protocol.as_str(),
                    connection.local_address,
                    connection.local_port,
                    connection.remote_address,
                    connection.remote_port,
                    connection.state,
                    scope.as_str(),
                    i64::from(external),
                    to_db_time(connection.first_seen),
                    to_db_time(now),
                ],
            )
            .map_err(db_error)?;
        }

        if !emit_fact || (!repeated && was_existing) {
            return Ok(None);
        }

        let entity = entity_key_for_image(
            connection.image_path.as_deref(),
            &stable_key(&["network-entity", &connection.pid.to_string(), boot_id]),
        );
        let kind = if repeated {
            "network_repeated"
        } else {
            "network_connected"
        };
        let mut fact = Fact::new(
            kind,
            entity,
            format!(
                "{} {}:{}",
                connection
                    .process_name
                    .as_deref()
                    .unwrap_or("unknown process"),
                connection.remote_address.as_deref().unwrap_or("local"),
                connection.remote_port.unwrap_or(0)
            ),
        );
        fact.timestamp = now;
        fact.process_id = Some(connection.pid);
        fact.image_path = connection.image_path.clone();
        fact.remote_address = connection.remote_address.clone();
        fact.remote_port = connection.remote_port;
        fact.path_scope = scope;
        fact.source = "network".to_string();
        fact.details
            .insert("protocol".into(), connection.protocol.as_str().into());
        fact.details
            .insert("local_address".into(), connection.local_address.clone());
        fact.details
            .insert("local_port".into(), connection.local_port.to_string());
        fact.details
            .insert("state".into(), connection.state.clone());
        fact.details.insert("external".into(), external.to_string());
        fact.details
            .insert("session_count".into(), new_count.to_string());
        Ok(Some(fact))
    }

    pub fn list_network(
        &self,
        search: Option<&str>,
        protocol: Option<&str>,
        external_only: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Paged<NetworkConnection>> {
        let limit = limit.clamp(1, 200);
        let offset = offset.max(0);
        let pattern = search
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", value.replace(['%', '_'], "")));
        let protocol = protocol.filter(|value| !value.is_empty());

        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM network_connections
                 WHERE (?1 IS NULL OR process_name LIKE ?1 OR image_path LIKE ?1 OR remote_address LIKE ?1)
                   AND (?2 IS NULL OR protocol = ?2)
                   AND (?3 = 0 OR is_external = 1)",
                params![pattern, protocol, i64::from(external_only)],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let sql = format!(
            "SELECT {NETWORK_COLUMNS} FROM network_connections
             WHERE (?1 IS NULL OR process_name LIKE ?1 OR image_path LIKE ?1 OR remote_address LIKE ?1)
               AND (?2 IS NULL OR protocol = ?2)
               AND (?3 = 0 OR is_external = 1)
             ORDER BY is_external DESC, last_seen DESC
             LIMIT ?4 OFFSET ?5"
        );
        let mut statement = conn.prepare(&sql).map_err(db_error)?;
        let rows = statement
            .query_map(
                params![pattern, protocol, i64::from(external_only), limit, offset],
                map_network,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }

    pub fn count_network(&self) -> Result<(i64, i64)> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN state = 'Listen' THEN 1 ELSE 0 END), 0)
             FROM network_connections",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(db_error)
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

pub(crate) fn map_network(row: &Row<'_>) -> rusqlite::Result<NetworkConnection> {
    let protocol: String = row.get(4)?;
    let scope: String = row.get(10)?;
    Ok(NetworkConnection {
        identity: row.get(0)?,
        pid: row.get(1)?,
        process_name: row.get(2)?,
        image_path: row.get(3)?,
        protocol: if protocol == "udp" {
            Protocol::Udp
        } else {
            Protocol::Tcp
        },
        local_address: row.get(5)?,
        local_port: row.get(6)?,
        remote_address: row.get(7)?,
        remote_port: row.get(8)?,
        state: row.get(9)?,
        path_scope: PathScope::from_str_lossy(&scope),
        is_external: row.get::<_, i64>(11)? != 0,
        first_seen: parse_db_time(&row.get::<_, String>(12)?).unwrap_or_else(now_utc),
        last_seen: parse_db_time(&row.get::<_, String>(13)?).unwrap_or_else(now_utc),
        session_count: row.get::<_, i64>(14)?.max(0) as u32,
    })
}
