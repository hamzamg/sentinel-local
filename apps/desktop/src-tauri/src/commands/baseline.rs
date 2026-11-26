use super::*;

#[tauri::command]
pub fn get_baseline(
    state: State<'_, AppState>,
    item_state: Option<String>,
    item_type: Option<String>,
    limit_count: Option<i64>,
    offset_count: Option<i64>,
) -> CommandResult<Paged<BaselineItem>> {
    result(state.storage.list_baseline_items(
        item_state.as_deref(),
        item_type.as_deref(),
        limit(limit_count, 100),
        offset(offset_count),
        false,
    ))
}

#[tauri::command]
pub fn approve_baseline_item(
    state: State<'_, AppState>,
    item_id: i64,
    reason: String,
    expires_days: Option<u32>,
) -> CommandResult<BaselineItem> {
    let reason = text(&reason, 500)?;
    sentinel_baseline::validate_approval_reason(&reason).map_err(CommandError::from)?;
    result(
        state
            .storage
            .approve_baseline_item(item_id, &reason, expires_days, "local-user"),
    )
}

#[tauri::command]
pub fn list_trusted_items(state: State<'_, AppState>) -> CommandResult<Vec<TrustedItem>> {
    result(state.storage.list_trusted_items(200))
}
