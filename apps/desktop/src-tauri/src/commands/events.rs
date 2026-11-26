use super::*;

#[tauri::command]
pub fn list_events(
    state: State<'_, AppState>,
    filter: EventFilter,
) -> CommandResult<Paged<EventRecord>> {
    result(state.storage.list_events(&filter))
}

#[tauri::command]
pub fn list_event_kinds(state: State<'_, AppState>) -> CommandResult<Vec<(String, i64)>> {
    result(state.storage.event_kinds(50))
}

#[tauri::command]
pub fn get_event_record(
    state: State<'_, AppState>,
    event_key: String,
) -> CommandResult<Option<EventRecord>> {
    let event_key = text(&event_key, 256)?;
    result(state.storage.event_by_key(&event_key))
}
