use super::*;

#[tauri::command]
pub fn list_services(
    state: State<'_, AppState>,
    search: Option<String>,
    include_absent: Option<bool>,
    limit_count: Option<i64>,
    offset_count: Option<i64>,
) -> CommandResult<Paged<sentinel_core::model::ServiceInfo>> {
    result(state.storage.list_services(
        search.as_deref(),
        include_absent.unwrap_or(false),
        limit(limit_count, 100),
        offset(offset_count),
    ))
}

#[tauri::command]
pub fn list_startup(
    state: State<'_, AppState>,
    search: Option<String>,
    include_absent: Option<bool>,
    limit_count: Option<i64>,
    offset_count: Option<i64>,
) -> CommandResult<Paged<sentinel_core::model::StartupEntry>> {
    result(state.storage.list_startup(
        search.as_deref(),
        include_absent.unwrap_or(false),
        limit(limit_count, 100),
        offset(offset_count),
    ))
}

#[tauri::command]
pub fn list_tasks(
    state: State<'_, AppState>,
    search: Option<String>,
    include_absent: Option<bool>,
    limit_count: Option<i64>,
    offset_count: Option<i64>,
) -> CommandResult<Paged<sentinel_core::model::ScheduledTaskInfo>> {
    result(state.storage.list_tasks(
        search.as_deref(),
        include_absent.unwrap_or(false),
        limit(limit_count, 100),
        offset(offset_count),
    ))
}

#[tauri::command]
pub fn list_drivers(
    state: State<'_, AppState>,
    search: Option<String>,
    include_absent: Option<bool>,
    limit_count: Option<i64>,
    offset_count: Option<i64>,
) -> CommandResult<Paged<sentinel_core::model::DriverInfo>> {
    result(state.storage.list_drivers(
        search.as_deref(),
        include_absent.unwrap_or(false),
        limit(limit_count, 100),
        offset(offset_count),
    ))
}
