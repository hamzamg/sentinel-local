use super::*;

#[tauri::command]
pub fn list_network(
    state: State<'_, AppState>,
    search: Option<String>,
    protocol: Option<String>,
    external_only: Option<bool>,
    limit_count: Option<i64>,
    offset_count: Option<i64>,
) -> CommandResult<Paged<NetworkConnection>> {
    result(state.storage.list_network(
        search.as_deref(),
        protocol.as_deref(),
        external_only.unwrap_or(false),
        limit(limit_count, 100),
        offset(offset_count),
    ))
}
