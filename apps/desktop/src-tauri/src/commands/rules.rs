use super::*;

#[tauri::command]
pub fn reload_rules(state: State<'_, AppState>) -> CommandResult<usize> {
    result(state.collector.reload_rules())
}

#[tauri::command]
pub fn get_rules(state: State<'_, AppState>) -> Vec<std::collections::BTreeMap<String, String>> {
    sentinel_rules::rule_summaries(&state.rules.read())
}

#[tauri::command]
pub fn set_rule_enabled(
    state: State<'_, AppState>,
    rule_id: String,
    enabled: bool,
) -> CommandResult<usize> {
    let rule_id = text(&rule_id, 64)?;
    let rule = state
        .rules
        .read()
        .rules
        .iter()
        .find(|rule| rule.id == rule_id)
        .cloned()
        .ok_or_else(|| CommandError {
            code: "not_found".into(),
            message: format!("rule {rule_id} was not found"),
        })?;
    let path = std::path::PathBuf::from(&rule.source_path);
    if path.as_os_str().is_empty() {
        return Err(CommandError {
            code: "not_found".into(),
            message: "the rule has no source path".into(),
        });
    }
    result(ensure_path_within(&path, &state.paths.rules_dir))?;
    let original = std::fs::read_to_string(&path)?;
    sentinel_rules::set_rule_enabled_file(&path, enabled).map_err(CommandError::from)?;
    match state.collector.reload_rules() {
        Ok(count) => {
            result(state.storage.audit(
                "local-user",
                "rules.toggle",
                &format!("rule {rule_id} enabled={enabled}; {count} rules active"),
            ))?;
            Ok(count)
        }
        Err(error) => {
            let _ = std::fs::write(&path, original);
            let _ = state.collector.reload_rules();
            Err(CommandError::from(error))
        }
    }
}
