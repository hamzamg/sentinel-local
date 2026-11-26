use super::*;

impl Storage {
    pub fn sync_drivers(&self, items: &[DriverInfo], emit_facts: bool) -> Result<Vec<Fact>> {
        let conn = self.conn.lock();
        let baseline_exists = self.baseline_exists_locked(&conn)?;
        let mut facts = Vec::new();
        for item in items {
            let key = stable_key(&["driver", &item.name.to_ascii_lowercase()]);
            let hash = content_hash(&(
                &item.display_name,
                &item.state,
                &item.start_mode,
                &item.image_path,
                item.signature.status.as_str(),
            ))?;
            let known = self.baseline_contains_locked(&conn, "driver", &item.name)?;
            let is_new = baseline_exists && !known;
            let existing: Option<String> = conn
                .query_row(
                    "SELECT content_hash FROM driver_observations WHERE driver_key = ?1",
                    [&key],
                    |row| row.get(0),
                )
                .optional()
                .map_err(db_error)?;
            match existing {
                None => {
                    conn.execute(
                        "INSERT INTO driver_observations (
                            driver_key, name, display_name, state, start_mode, image_path,
                            signature_status, signer, content_hash, present, is_new, first_seen, last_seen
                        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,1,?10,?11,?12)",
                        params![
                            key,
                            item.name,
                            item.display_name,
                            item.state,
                            item.start_mode,
                            item.image_path,
                            item.signature.status.as_str(),
                            item.signature.signer,
                            hash,
                            i64::from(is_new),
                            to_db_time(item.first_seen),
                            to_db_time(item.last_seen),
                        ],
                    )
                    .map_err(db_error)?;
                    if emit_facts && baseline_exists {
                        facts.push(driver_fact("driver_created", item));
                    }
                }
                Some(previous) => {
                    conn.execute(
                        "UPDATE driver_observations SET display_name=?2, state=?3, start_mode=?4,
                            image_path=?5, signature_status=?6, signer=?7, content_hash=?8,
                            present=1, last_seen=?9 WHERE driver_key=?1",
                        params![
                            key,
                            item.display_name,
                            item.state,
                            item.start_mode,
                            item.image_path,
                            item.signature.status.as_str(),
                            item.signature.signer,
                            hash,
                            to_db_time(item.last_seen),
                        ],
                    )
                    .map_err(db_error)?;
                    if emit_facts && previous != hash {
                        facts.push(driver_fact("driver_changed", item));
                    }
                }
            }
        }
        let mut keys = Vec::new();
        for item in items {
            keys.push(stable_key(&["driver", &item.name.to_ascii_lowercase()]));
        }
        let key_refs = keys.iter().map(String::as_str).collect::<Vec<_>>();
        mark_absent(
            &conn,
            "driver_observations",
            "driver_key",
            &key_refs,
            &to_db_time(now_utc()),
        )?;
        Ok(facts)
    }

    pub fn list_drivers(
        &self,
        search: Option<&str>,
        include_absent: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Paged<DriverInfo>> {
        let (limit, offset, pattern) = list_params(search, limit, offset);
        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM driver_observations
                 WHERE (?1 = 1 OR present = 1)
                   AND (?2 IS NULL OR name LIKE ?2 OR display_name LIKE ?2 OR image_path LIKE ?2)",
                params![i64::from(include_absent), pattern],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut statement = conn
            .prepare(
                "SELECT name, display_name, state, start_mode, image_path, signature_status, signer,
                        first_seen, last_seen, is_new
                 FROM driver_observations
                 WHERE (?1 = 1 OR present = 1)
                   AND (?2 IS NULL OR name LIKE ?2 OR display_name LIKE ?2 OR image_path LIKE ?2)
                 ORDER BY is_new DESC, name COLLATE NOCASE
                 LIMIT ?3 OFFSET ?4",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(
                params![i64::from(include_absent), pattern, limit, offset],
                map_driver,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }
}

fn driver_fact(kind: &str, item: &DriverInfo) -> Fact {
    let entity = entity_key_for_image(
        item.image_path.as_deref(),
        &stable_key(&["driver", &item.name.to_ascii_lowercase()]),
    );
    let mut fact = Fact::new(kind, entity, item.name.clone());
    fact.image_path = item.image_path.clone();
    fact.path_scope = item
        .image_path
        .as_deref()
        .map(classify_path)
        .unwrap_or(PathScope::Other);
    fact.signature_status = item.signature.status;
    fact.source = "driver".to_string();
    fact.details.insert("driver_name".into(), item.name.clone());
    fact.details.insert("state".into(), item.state.clone());
    fact.details
        .insert("start_mode".into(), item.start_mode.clone());
    if let Some(path) = &item.image_path {
        fact.details.insert("image_path".into(), path.clone());
    }
    fact
}

fn map_driver(row: &Row<'_>) -> rusqlite::Result<DriverInfo> {
    let status_text: String = row.get(5)?;
    Ok(DriverInfo {
        name: row.get(0)?,
        display_name: row.get(1)?,
        state: row.get(2)?,
        start_mode: row.get(3)?,
        image_path: row.get(4)?,
        signature: signature_info(signature_status(&status_text), row.get(6)?),
        first_seen: parse_db_time(&row.get::<_, String>(7)?).unwrap_or_else(now_utc),
        last_seen: parse_db_time(&row.get::<_, String>(8)?).unwrap_or_else(now_utc),
        is_new: row.get::<_, i64>(9)? != 0,
    })
}
