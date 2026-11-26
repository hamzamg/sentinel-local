use super::*;

#[tauri::command]
pub fn list_processes(
    state: State<'_, AppState>,
    search: Option<String>,
    scope: Option<String>,
    limit_count: Option<i64>,
    offset_count: Option<i64>,
) -> CommandResult<Paged<ProcessInfo>> {
    result(state.storage.list_processes(
        search.as_deref(),
        scope.as_deref(),
        limit(limit_count, 100),
        offset(offset_count),
    ))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessDetail {
    pub process: ProcessInfo,
    pub network: Vec<NetworkConnection>,
    pub alerts: Vec<Alert>,
}

#[tauri::command]
pub fn get_process(state: State<'_, AppState>, identity: String) -> CommandResult<ProcessDetail> {
    let identity = text(&identity, 128)?;
    let process = result(state.storage.get_process(&identity))?;
    let network = result(state.storage.process_network(process.pid, 200))?;
    let entity =
        sentinel_core::util::entity_key_for_image(process.image_path.as_deref(), &process.identity);
    let alerts = result(state.storage.process_alerts(&entity))?;
    Ok(ProcessDetail {
        process,
        network,
        alerts,
    })
}

#[tauri::command]
pub fn hash_process(state: State<'_, AppState>, identity: String) -> CommandResult<String> {
    let identity = text(&identity, 128)?;
    let process = result(state.storage.get_process(&identity))?;
    let path = process.image_path.ok_or_else(|| CommandError {
        code: "not_found".into(),
        message: "the process image path is unavailable (access denied or exited)".into(),
    })?;
    let hash = result(sentinel_windows::sha256_file(std::path::Path::new(&path)))?;
    result(state.storage.set_process_hash(&identity, &hash))?;
    result(state.storage.audit(
        "local-user",
        "process.hash",
        &format!("hash requested for process {identity}"),
    ))?;
    Ok(hash)
}

#[tauri::command]
pub fn verify_process_signature(
    state: State<'_, AppState>,
    identity: String,
) -> CommandResult<sentinel_core::model::SignatureInfo> {
    let identity = text(&identity, 128)?;
    let process = result(state.storage.get_process(&identity))?;
    let path = process.image_path.ok_or_else(|| CommandError {
        code: "not_found".into(),
        message: "the process image path is unavailable".into(),
    })?;
    let signature = sentinel_windows::verify_signature(std::path::Path::new(&path));
    result(state.storage.set_process_signature(&identity, &signature))?;
    result(state.storage.audit(
        "local-user",
        "process.signature",
        &format!("signature checked for process {identity}"),
    ))?;
    Ok(signature)
}
