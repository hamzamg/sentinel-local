use super::*;

impl Storage {
    pub fn sync_tasks(&self, items: &[ScheduledTaskInfo], emit_facts: bool) -> Result<Vec<Fact>> {
        let conn = self.conn.lock();
        let baseline_exists = self.baseline_exists_locked(&conn)?;
        let mut facts = Vec::new();
        for item in items {
            let actions_json = json_string(&item.action_paths)?;
            let summaries_json = json_string(&item.action_summaries)?;
            let triggers_json = json_string(&item.triggers)?;
            let hash = content_hash(&(
                &item.state,
                &item.principal,
                &item.run_level,
                &item.action_paths,
                &item.action_summaries,
                &item.triggers,
                item.last_result,
                item.signature.status.as_str(),
                item.signature.signer.as_deref(),
            ))?;
            let known = self.baseline_contains_locked(&conn, "task", &item.task_key)?;
            let is_new = baseline_exists && !known;
            let existing: Option<String> = conn
                .query_row(
                    "SELECT content_hash FROM scheduled_task_snapshots WHERE task_key = ?1",
                    [&item.task_key],
                    |row| row.get(0),
                )
                .optional()
                .map_err(db_error)?;
            match existing {
                None => {
                    conn.execute(
                        "INSERT INTO scheduled_task_snapshots (
                            task_key, task_path, task_name, state, author, principal, run_level,
                            action_paths_json, action_summaries_json, triggers_json, last_run,
                            next_run, last_result, signature_status, signer, content_hash, present,
                            is_new, first_seen, last_seen
                        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,1,?17,?18,?19)",
                        params![
                            item.task_key,
                            item.task_path,
                            item.task_name,
                            item.state,
                            item.author,
                            item.principal,
                            item.run_level,
                            actions_json,
                            summaries_json,
                            triggers_json,
                            item.last_run.map(to_db_time),
                            item.next_run.map(to_db_time),
                            item.last_result,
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
                        facts.push(task_fact("task_created", item));
                    }
                }
                Some(previous) => {
                    conn.execute(
                        "UPDATE scheduled_task_snapshots SET state=?2, author=?3, principal=?4,
                            run_level=?5, action_paths_json=?6, action_summaries_json=?7,
                            triggers_json=?8, last_run=?9, next_run=?10, last_result=?11,
                            signature_status=?12, signer=?13, content_hash=?14, present=1,
                            last_seen=?15
                         WHERE task_key=?1",
                        params![
                            item.task_key,
                            item.state,
                            item.author,
                            item.principal,
                            item.run_level,
                            actions_json,
                            summaries_json,
                            triggers_json,
                            item.last_run.map(to_db_time),
                            item.next_run.map(to_db_time),
                            item.last_result,
                            item.signature.status.as_str(),
                            item.signature.signer,
                            hash,
                            to_db_time(item.last_seen),
                        ],
                    )
                    .map_err(db_error)?;
                    if emit_facts && previous != hash {
                        facts.push(task_fact("task_changed", item));
                    }
                }
            }
        }
        let keys = items
            .iter()
            .map(|item| item.task_key.as_str())
            .collect::<Vec<_>>();
        mark_absent(
            &conn,
            "scheduled_task_snapshots",
            "task_key",
            &keys,
            &to_db_time(now_utc()),
        )?;
        Ok(facts)
    }

    pub fn list_tasks(
        &self,
        search: Option<&str>,
        include_absent: bool,
        limit: i64,
        offset: i64,
    ) -> Result<Paged<ScheduledTaskInfo>> {
        let (limit, offset, pattern) = list_params(search, limit, offset);
        let conn = self.conn.lock();
        let total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM scheduled_task_snapshots
                 WHERE (?1 = 1 OR present = 1)
                   AND (?2 IS NULL OR task_name LIKE ?2 OR task_path LIKE ?2 OR principal LIKE ?2)",
                params![i64::from(include_absent), pattern],
                |row| row.get(0),
            )
            .map_err(db_error)?;
        let mut statement = conn
            .prepare(
                "SELECT task_key, task_path, task_name, state, author, principal, run_level,
                        action_paths_json, action_summaries_json, triggers_json, last_run, next_run,
                        last_result, signature_status, signer, first_seen, last_seen, is_new
                 FROM scheduled_task_snapshots
                 WHERE (?1 = 1 OR present = 1)
                   AND (?2 IS NULL OR task_name LIKE ?2 OR task_path LIKE ?2 OR principal LIKE ?2)
                 ORDER BY is_new DESC, task_path COLLATE NOCASE, task_name COLLATE NOCASE
                 LIMIT ?3 OFFSET ?4",
            )
            .map_err(db_error)?;
        let rows = statement
            .query_map(
                params![i64::from(include_absent), pattern, limit, offset],
                map_task,
            )
            .map_err(db_error)?;
        let items = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        Ok(Paged::new(items, total, offset, limit))
    }

    pub fn get_task(&self, task_key: &str) -> Result<ScheduledTaskInfo> {
        let conn = self.conn.lock();
        conn.query_row(
            "SELECT task_key, task_path, task_name, state, author, principal, run_level,
                    action_paths_json, action_summaries_json, triggers_json, last_run, next_run,
                    last_result, signature_status, signer, first_seen, last_seen, is_new
             FROM scheduled_task_snapshots WHERE task_key = ?1",
            [task_key],
            map_task,
        )
        .map_err(|error| not_found(error, "task", task_key))
    }
}

fn task_fact(kind: &str, item: &ScheduledTaskInfo) -> Fact {
    let path = item.action_paths.first();
    let entity = entity_key_for_image(
        path.map(String::as_str),
        &stable_key(&["task", &item.task_key.to_ascii_lowercase()]),
    );
    let mut fact = Fact::new(kind, entity, item.task_name.clone());
    fact.image_path = path.cloned();
    fact.path_scope = path
        .map(|value| classify_path(value))
        .unwrap_or(PathScope::Other);
    fact.account = item.principal.clone();
    fact.source = "task".to_string();
    fact.details
        .insert("task_key".into(), item.task_key.clone());
    fact.details
        .insert("task_path".into(), item.task_path.clone());
    fact.details.insert(
        "principal".into(),
        item.principal.clone().unwrap_or_default(),
    );
    fact.details.insert(
        "run_level".into(),
        item.run_level.clone().unwrap_or_default(),
    );
    if let Some(action) = item.action_summaries.first() {
        fact.details
            .insert("action".into(), truncate_chars(action, 512));
    }
    fact
}

fn map_task(row: &Row<'_>) -> rusqlite::Result<ScheduledTaskInfo> {
    let actions: String = row.get(7)?;
    let summaries: String = row.get(8)?;
    let triggers: String = row.get(9)?;
    let last_run: Option<String> = row.get(10)?;
    let next_run: Option<String> = row.get(11)?;
    let signature_status_text: String = row.get(13)?;
    Ok(ScheduledTaskInfo {
        task_key: row.get(0)?,
        task_path: row.get(1)?,
        task_name: row.get(2)?,
        state: row.get(3)?,
        author: row.get(4)?,
        principal: row.get(5)?,
        run_level: row.get(6)?,
        action_paths: json_value(&actions).unwrap_or_default(),
        action_summaries: json_value(&summaries).unwrap_or_default(),
        triggers: json_value(&triggers).unwrap_or_default(),
        last_run: last_run.as_deref().and_then(parse_db_time),
        next_run: next_run.as_deref().and_then(parse_db_time),
        last_result: row.get(12)?,
        signature: signature_info(signature_status(&signature_status_text), row.get(14)?),
        first_seen: parse_db_time(&row.get::<_, String>(15)?).unwrap_or_else(now_utc),
        last_seen: parse_db_time(&row.get::<_, String>(16)?).unwrap_or_else(now_utc),
        is_new: row.get::<_, i64>(17)? != 0,
    })
}
