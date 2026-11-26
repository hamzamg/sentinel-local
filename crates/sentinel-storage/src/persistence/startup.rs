use super::*;

impl Storage {
    pub fn sync_startup(&self, items: &[StartupEntry], emit_facts: bool) -> Result<Vec<Fact>> {
        let conn = self.conn.lock();
        let baseline_exists = self.baseline_exists_locked(&conn)?;
        let mut facts = Vec::new();
        for item in items {
            let hash = content_hash(&(
                &item.location,
                &item.source,
                &item.target_path,
                &item.command_line,
                item.signature.status.as_str(),
                item.signature.signer.as_deref(),
            ))?;
            let known = self.baseline_contains_locked(&conn, "startup", &item.entry_key)?;
            let is_new = baseline_exists && !known;
            let existing: Option<String> = conn
                .query_row(
                    "SELECT content_hash FROM startup_entries WHERE entry_key = ?1",
                    [&item.entry_key],
                    |row| row.get(0),
                )
                .optional()
                .map_err(db_error)?;
            match existing {
                None => {
                    conn.execute(
                        "INSERT INTO startup_entries (
                            entry_key, name, location, source, target_path, command_line,
                            signature_status, signer, content_hash, present, is_new, first_seen,
                            last_seen
                        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,1,?10,?11,?12)",
                        params![
                            item.entry_key,
                            item.name,
                            item.location,
                            item.source,
                            item.target_path,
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
                        facts.push(startup_fact("startup_created", item));
                    }
                }
                Some(previous) => {
                    conn.execute(
                        "UPDATE startup_entries SET location=?2, source=?3, target_path=?4,
                            command_line=?5, signature_status=?6, signer=?7, content_hash=?8,
                            present=1, last_seen=?9
                         WHERE entry_key=?1",
                        params![
                            item.entry_key,
                            item.location,
                            item.source,
                            item.target_path,
                            item.command_line,
                            item.signature.status.as_str(),
                            item.signature.signer,
                            hash,
                            to_db_time(item.last_seen),
                        ],
                    )
                    .map_err(db_error)?;
                    if emit_facts && previous != hash {
                        facts.push(startup_fact("startup_changed", item));
                    }
                }
            }
        }
        let keys = items
            .iter()
            .map(|item| item.entry_key.as_str())
            .collect::<Vec<_>>();
        mark_absent(
            &conn,
            "startup_entries",
            "entry_key",
            &keys,
            &to_db_time(now_utc()),
        )?;
        Ok(facts)
    }

    pub fn list_startup(
        &self,
        search: Option<&str>,
        include_absent: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Paged<StartupEntry>> {
        let (limit, offset, pattern) = list_params(search, limit, offset);
        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM startup_entries
                 WHERE (?1 = 1 OR present = 1)
                   AND (?2 IS NULL OR name LIKE ?2 OR target_path LIKE ?2 OR location LIKE ?2)",
                params![i64::from(include_absent), pattern],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut statement = conn
            .prepare(
                "SELECT entry_key, name, location, source, target_path, command_line,
                        signature_status, signer, first_seen, last_seen, is_new
                 FROM startup_entries
                 WHERE (?1 = 1 OR present = 1)
                   AND (?2 IS NULL OR name LIKE ?2 OR target_path LIKE ?2 OR location LIKE ?2)
                 ORDER BY is_new DESC, source, name COLLATE NOCASE
                 LIMIT ?3 OFFSET ?4",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(
                params![i64::from(include_absent), pattern, limit, offset],
                map_startup,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }
}

fn startup_fact(kind: &str, item: &StartupEntry) -> Fact {
    let entity = entity_key_for_image(
        item.target_path.as_deref(),
        &stable_key(&["startup", &item.entry_key.to_ascii_lowercase()]),
    );
    let mut fact = Fact::new(kind, entity, item.name.clone());
    fact.image_path = item.target_path.clone();
    fact.path_scope = item
        .target_path
        .as_deref()
        .map(classify_path)
        .unwrap_or(PathScope::Other);
    fact.signature_status = item.signature.status;
    fact.source = "startup".to_string();
    fact.details
        .insert("entry_key".into(), item.entry_key.clone());
    fact.details
        .insert("location".into(), item.location.clone());
    fact.details.insert("source".into(), item.source.clone());
    if let Some(target) = &item.target_path {
        fact.details.insert("target_path".into(), target.clone());
    }
    if let Some(command) = &item.command_line {
        fact.details
            .insert("command_line".into(), truncate_chars(command, 512));
    }
    fact
}

fn map_startup(row: &Row<'_>) -> rusqlite::Result<StartupEntry> {
    let signature_status_text: String = row.get(6)?;
    let mut signature = signature_info(signature_status(&signature_status_text), row.get(7)?);
    signature.checked_at = None;
    Ok(StartupEntry {
        entry_key: row.get(0)?,
        name: row.get(1)?,
        location: row.get(2)?,
        source: row.get(3)?,
        target_path: row.get(4)?,
        command_line: row.get(5)?,
        signature,
        first_seen: parse_db_time(&row.get::<_, String>(8)?).unwrap_or_else(now_utc),
        last_seen: parse_db_time(&row.get::<_, String>(9)?).unwrap_or_else(now_utc),
        is_new: row.get::<_, i64>(10)? != 0,
    })
}
