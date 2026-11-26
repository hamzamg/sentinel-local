use super::*;

#[tauri::command]
pub fn list_alerts(state: State<'_, AppState>, filter: AlertFilter) -> CommandResult<Paged<Alert>> {
    result(state.storage.list_alerts(&filter))
}

#[tauri::command]
pub fn get_alert(state: State<'_, AppState>, alert_id: i64) -> CommandResult<Alert> {
    if alert_id <= 0 {
        return Err(CommandError {
            code: "validation_error".into(),
            message: "invalid alert id".into(),
        });
    }
    result(state.storage.get_alert(alert_id))
}

#[tauri::command]
pub fn update_alert_status(
    state: State<'_, AppState>,
    alert_id: i64,
    status: String,
    note: Option<String>,
) -> CommandResult<Alert> {
    let status =
        AlertStatus::from_str_lossy(&status.to_ascii_lowercase()).ok_or_else(|| CommandError {
            code: "validation_error".into(),
            message: "unknown alert status".into(),
        })?;
    let current = result(state.storage.get_alert(alert_id))?;
    sentinel_alerts::validate_transition(current.status, status).map_err(CommandError::from)?;
    let note = note
        .as_deref()
        .map(|value| text(value, 2_000))
        .transpose()?;
    result(
        state
            .storage
            .update_alert_status(alert_id, status, note.as_deref(), "local-user"),
    )
}

#[tauri::command]
pub fn add_alert_note(
    state: State<'_, AppState>,
    alert_id: i64,
    note: String,
) -> CommandResult<Alert> {
    let note = text(&note, 2_000)?;
    result(state.storage.add_alert_note(alert_id, &note, "local-user"))
}

#[tauri::command]
pub fn list_investigations(state: State<'_, AppState>) -> CommandResult<Vec<Alert>> {
    let alerts = result(state.storage.open_alerts(200))?;
    Ok(alerts
        .into_iter()
        .filter(|alert| alert.severity.rank() >= Severity::High.rank())
        .collect())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteInput {
    pub alert_id: i64,
    pub note: String,
}

#[tauri::command]
pub fn note_alert(state: State<'_, AppState>, input: NoteInput) -> CommandResult<Alert> {
    result(
        state
            .storage
            .add_alert_note(input.alert_id, &text(&input.note, 2_000)?, "local-user"),
    )
}
