use super::*;

impl Storage {
    pub fn sync_services(&self, items: &[ServiceInfo], emit_facts: bool) -> Result<Vec<Fact>> {
        let conn = self.conn.lock();
        let baseline_exists = self.baseline_exists_locked(&conn)?;
        let mut facts = Vec::new();
        for item in items {
            let hash = content_hash(&(
                &item.display_name,
                &item.state,
                &item.start_mode,
                &item.account,
                &item.image_path,
                &item.command_line,
                item.signature.status.as_str(),
                item.signature.signer.as_deref(),
            ))?;
            let known = self.baseline_contains_locked(&conn, "service", &item.name)?;
            let is_new = baseline_exists && !known;
            let existing: Option<String> = conn
                .query_row(
                    "SELECT content_hash FROM service_snapshots WHERE name = ?1",
                    [&item.name],
                    |row| row.get(0),
                )
                .optional()
                .map_err(db_error)?;
            match existing {
                None => {
                    conn.execute(
                        "INSERT INTO service_snapshots (
                            name, display_name, state, start_mode, account, image_path, command_line,
                            signature_status, signer, content_hash, present, is_new, first_seen, last_seen
                        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,1,?11,?12,?13)",
                        params![
                            item.name,
                            item.display_name,
                            item.state,
                            item.start_mode,
                            item.account,
                            item.image_path,
                            item.command_line,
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
                        facts.push(service_fact("service_created", item));
                    }
                }
                Some(previous) => {
                    conn.execute(
                        "UPDATE service_snapshots SET display_name=?2, state=?3, start_mode=?4,
                            account=?5, image_path=?6, command_line=?7, signature_status=?8,
                            signer=?9, content_hash=?10, present=1, last_seen=?11
                         WHERE name=?1",
                        params![
                            item.name,
                            item.display_name,
                            item.state,
                            item.start_mode,
                            item.account,
                            item.image_path,
                            item.command_line,
                            item.signature.status.as_str(),
                            item.signature.signer,
                            hash,
                            to_db_time(item.last_seen),
                        ],
                    )
                    .map_err(db_error)?;
                    if emit_facts && previous != hash {
                        facts.push(service_fact("service_changed", item));
                    }
                }
            }
        }
        let names = items
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>();
        mark_absent(
            &conn,
            "service_snapshots",
            "name",
            &names,
            &to_db_time(now_utc()),
        )?;
        Ok(facts)
    }

    pub fn list_services(
        &self,
        search: Option<&str>,
        include_absent: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Paged<ServiceInfo>> {
        let (limit, offset, pattern) = list_params(search, limit, offset);
        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM service_snapshots
                 WHERE (?1 = 1 OR present = 1)
                   AND (?2 IS NULL OR name LIKE ?2 OR display_name LIKE ?2 OR image_path LIKE ?2)",
                params![i64::from(include_absent), pattern],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut statement = conn
            .prepare(
                "SELECT name, display_name, state, start_mode, account, image_path, command_line,
                        signature_status, signer, first_seen, last_seen, is_new
                 FROM service_snapshots
                 WHERE (?1 = 1 OR present = 1)
                   AND (?2 IS NULL OR name LIKE ?2 OR display_name LIKE ?2 OR image_path LIKE ?2)
                 ORDER BY is_new DESC, name COLLATE NOCASE
                 LIMIT ?3 OFFSET ?4",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(
                params![i64::from(include_absent), pattern, limit, offset],
                map_service,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }

    pub fn get_service(&self, name: &str) -> Result<ServiceInfo> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT name, display_name, state, start_mode, account, image_path, command_line,
                    signature_status, signer, first_seen, last_seen, is_new
             FROM service_snapshots WHERE name = ?1",
            [name],
            map_service,
        )
        .map_err(|error| not_found(error, "service", name))
    }
}

fn service_fact(kind: &str, item: &ServiceInfo) -> Fact {
    let entity = entity_key_for_image(
        item.image_path.as_deref(),
        &stable_key(&["service", &item.name.to_ascii_lowercase()]),
    );
    let mut fact = Fact::new(kind, entity, item.name.clone());
    fact.signature_status = item.signature.status;
    fact.path_scope = item
        .image_path
        .as_deref()
        .map(classify_path)
        .unwrap_or(PathScope::Other);
    fact.image_path = item.image_path.clone();
    fact.account = Some(item.account.clone());
    fact.source = "service".to_string();
    fact.details
        .insert("service_name".into(), item.name.clone());
    fact.details
        .insert("display_name".into(), item.display_name.clone());
    fact.details.insert("state".into(), item.state.clone());
    fact.details
        .insert("start_mode".into(), item.start_mode.clone());
    fact.details.insert("account".into(), item.account.clone());
    if let Some(path) = &item.image_path {
        fact.details.insert("image_path".into(), path.clone());
    }
    if let Some(command) = &item.command_line {
        fact.details
            .insert("command_line".into(), truncate_chars(command, 512));
    }
    fact
}

fn map_service(row: &Row<'_>) -> rusqlite::Result<ServiceInfo> {
    let signature_status_text: String = row.get(7)?;
    Ok(ServiceInfo {
        name: row.get(0)?,
        display_name: row.get(1)?,
        state: row.get(2)?,
        start_mode: row.get(3)?,
        account: row.get(4)?,
        image_path: row.get(5)?,
        command_line: row.get(6)?,
        signature: signature_info(signature_status(&signature_status_text), row.get(8)?),
        first_seen: parse_db_time(&row.get::<_, String>(9)?).unwrap_or_else(now_utc),
        last_seen: parse_db_time(&row.get::<_, String>(10)?).unwrap_or_else(now_utc),
        is_new: row.get::<_, i64>(11)? != 0,
    })
}
