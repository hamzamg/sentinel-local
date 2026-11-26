use super::*;
use std::os::windows::ffi::OsStrExt;
use tauri::Manager;
use windows::core::Owned;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bootstrap {
    pub app_version: String,
    pub data_dir: String,
    pub database_path: String,
    pub reports_dir: String,
    pub exports_dir: String,
    pub logs_dir: String,
    pub settings: AppSettings,
    pub monitoring_enabled: bool,
    pub sysmon_present: bool,
    pub security_log_readable: bool,
    pub rule_count: usize,
    pub baseline: Option<BaselineSummary>,
    pub os_name: Option<String>,
    pub is_admin: bool,
}

#[tauri::command]
pub fn get_bootstrap(state: State<'_, AppState>) -> CommandResult<Bootstrap> {
    let settings = state.settings.read().clone();
    let baseline = result(state.storage.baseline_summary())?;
    let system: Option<SystemStatus> = result(state.storage.get_latest_snapshot("system"))?;
    let is_admin = sentinel_windows::is_user_admin();
    Ok(Bootstrap {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        data_dir: state.paths.data_dir.to_string_lossy().to_string(),
        database_path: state.paths.database.to_string_lossy().to_string(),
        reports_dir: state.paths.reports_dir.to_string_lossy().to_string(),
        exports_dir: state.paths.exports_dir.to_string_lossy().to_string(),
        logs_dir: state.paths.logs_dir.to_string_lossy().to_string(),
        monitoring_enabled: settings.monitoring_enabled,
        sysmon_present: state.collector.sysmon_present(),
        security_log_readable: system
            .as_ref()
            .map(|value| value.security_log_readable)
            .unwrap_or(false),
        rule_count: state.rules.read().rules.len(),
        baseline,
        os_name: system.map(|value| value.os_name),
        is_admin,
        settings,
    })
}

/// Consume the alert id attached to the most recent notification. Called by
/// the frontend when the window receives focus after a notification click.
#[tauri::command]
pub fn take_pending_notification_alert(state: State<'_, AppState>) -> Option<i64> {
    let alert_id = state.pending_alert.swap(0, Ordering::SeqCst);
    (alert_id > 0).then_some(alert_id)
}

#[tauri::command]
pub fn get_overview(state: State<'_, AppState>) -> CommandResult<Overview> {
    result(state.storage.overview())
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckpointView {
    pub source: String,
    pub checkpoint: Option<String>,
    pub gap_count: i64,
    pub last_gap_detail: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthView {
    pub sources: Vec<SourceHealth>,
    pub checkpoints: Vec<CheckpointView>,
    pub event_gap_count: i64,
    pub dropped_events: i64,
    pub sysmon_present: bool,
    pub security_log_readable: bool,
    pub rules_loaded: usize,
    pub system: Option<SystemStatus>,
    pub database_path: String,
    pub database_integrity: Option<String>,
}

#[tauri::command]
pub fn get_health(state: State<'_, AppState>) -> CommandResult<HealthView> {
    let sources = result(state.storage.list_health())?;
    let checkpoints = result(state.storage.checkpoint_summary())?
        .into_iter()
        .map(
            |(source, checkpoint, gap_count, last_gap_detail)| CheckpointView {
                source,
                checkpoint,
                gap_count,
                last_gap_detail,
            },
        )
        .collect();
    let system: Option<SystemStatus> = result(state.storage.get_latest_snapshot("system"))?;
    Ok(HealthView {
        sources,
        checkpoints,
        event_gap_count: result(state.storage.total_gap_count())?,
        dropped_events: result(state.storage.total_dropped_events())?,
        sysmon_present: state.collector.sysmon_present(),
        security_log_readable: system
            .as_ref()
            .map(|value| value.security_log_readable)
            .unwrap_or(false),
        rules_loaded: state.rules.read().enabled_count(),
        system,
        database_path: state.paths.database.to_string_lossy().to_string(),
        database_integrity: result(state.storage.integrity_check()).ok(),
    })
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemView {
    pub system: Option<SystemStatus>,
    pub defender: Option<DefenderStatus>,
    pub firewalls: Vec<FirewallProfile>,
}

#[tauri::command]
pub fn get_system(state: State<'_, AppState>) -> CommandResult<SystemView> {
    Ok(SystemView {
        system: result(state.storage.get_latest_snapshot("system"))?,
        defender: result(state.storage.get_latest_snapshot("defender"))?,
        firewalls: result(state.storage.get_latest_snapshot("firewall"))?.unwrap_or_default(),
    })
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppSettings {
    state.settings.read().clone()
}

fn wide_path(path: &std::path::Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[tauri::command]
pub fn restart_as_admin(app: AppHandle, state: State<'_, AppState>) -> CommandResult<()> {
    if sentinel_windows::is_user_admin() {
        return Err(CommandError {
            code: "already_elevated".into(),
            message: "Sentinel Local is already running elevated".into(),
        });
    }
    let executable = std::env::current_exe()?;
    let wide_file = wide_path(&executable);
    let wide_operation: Vec<u16> = "runas".encode_utf16().chain(std::iter::once(0)).collect();
    // The binary is GUI-subsystem, so the elevated instance has no console to
    // inherit or create. SEE_MASK_NOCLOSEPROCESS lets us release the process
    // handle; SEE_MASK_NOASYNC completes the launch before this process exits.
    let mut execute = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: PCWSTR(wide_operation.as_ptr()),
        lpFile: PCWSTR(wide_file.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: `execute` is a correctly sized, properly aligned stack value with
    // cbSize set. lpVerb and lpFile point to NUL-terminated buffers that live
    // until after the call, and fMask requests a process handle. On success the
    // returned handle is owned and closed by the Owned guard below.
    if let Err(error) = unsafe { ShellExecuteExW(&mut execute) } {
        let cancelled = error.code() == HRESULT::from_win32(ERROR_CANCELLED.0);
        return Err(CommandError {
            code: if cancelled {
                "elevation_cancelled"
            } else {
                "elevation_failed"
            }
            .into(),
            message: if cancelled {
                "The UAC prompt was cancelled; Sentinel Local is still running without elevation"
                    .into()
            } else {
                format!("Windows did not start the elevated instance: {error}")
            },
        });
    }
    let elevated_process = if execute.hProcess.is_invalid() {
        None
    } else {
        Some(execute.hProcess.0 as isize)
    };
    // The UAC prompt was accepted and the elevated instance is starting. Stop
    // producers and flush WAL, then keep this process alive but hidden while the
    // elevated instance runs. In `tauri dev` this is required: exiting here makes
    // the Tauri CLI stop the Vite server, so the elevated app would open
    // http://localhost:1420 against a dead server. The hidden process keeps the
    // dev server alive and exits only after the elevated process exits.
    state.collector.stop();
    if let Err(error) = state.storage.checkpoint_truncate() {
        tracing::warn!(%error, "WAL checkpoint before elevated restart failed");
    }
    if let Err(error) = state.storage.audit(
        "local-user",
        "app.restart_admin",
        "requested an elevated restart through the Windows UAC prompt",
    ) {
        tracing::warn!(%error, "elevated restart audit write failed");
    }

    if cfg!(debug_assertions) {
        // In `tauri dev` the Tauri CLI owns the Vite server. Keep this process
        // hidden but alive so the elevated instance can load localhost:1420;
        // exit only after the elevated process exits.
        if let Some(window) = app.get_webview_window("main")
            && let Err(error) = window.hide()
        {
            tracing::warn!(%error, "could not hide the original window during elevated handoff");
        }

        match elevated_process {
            Some(raw) => {
                let app_for_wait = app.clone();
                std::thread::spawn(move || {
                    // SAFETY: the raw handle is the unowned value returned by
                    // ShellExecuteExW. Ownership is transferred exactly once
                    // into this Owned guard, which closes it via CloseHandle.
                    // No other thread closes or waits on it. WaitForSingleObject
                    // takes no pointer or buffer, and INFINITE has no alignment
                    // or length requirement.
                    let process = unsafe {
                        Owned::new(windows::Win32::Foundation::HANDLE(
                            raw as *mut core::ffi::c_void,
                        ))
                    };
                    // SAFETY: `process` owns a live process handle for the
                    // duration of this call; the wait has no pointer, buffer,
                    // alignment or length parameters.
                    unsafe {
                        let _ = WaitForSingleObject(*process, INFINITE);
                    }
                    app_for_wait.exit(0);
                });
            }
            None => app.exit(0),
        }
    } else {
        // Release builds do not need a Vite server. Close the handle and exit
        // immediately so the elevated instance has exclusive use of the DB.
        if let Some(raw) = elevated_process {
            // SAFETY: the raw handle is the unowned value returned by
            // ShellExecuteExW; it is transferred exactly once into Owned, which
            // closes it via CloseHandle.
            drop(unsafe {
                Owned::new(windows::Win32::Foundation::HANDLE(
                    raw as *mut core::ffi::c_void,
                ))
            });
        }
        app.exit(0);
    }
    Ok(())
}

#[tauri::command]
pub fn update_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> CommandResult<AppSettings> {
    let settings = settings.validated();
    let saved = result(state.storage.save_settings(&settings, "local-user"))?;
    *state.settings.write() = saved.clone();
    state.collector.update_settings(saved.clone());
    Ok(saved)
}

#[tauri::command]
pub fn set_monitoring(state: State<'_, AppState>, enabled: bool) -> CommandResult<AppSettings> {
    let mut settings = state.settings.read().clone();
    settings.monitoring_enabled = enabled;
    let saved = result(state.storage.save_settings(&settings, "local-user"))?;
    *state.settings.write() = saved.clone();
    state.collector.update_settings(saved.clone());
    if enabled {
        result(
            state
                .storage
                .audit("local-user", "monitoring.resume", "monitoring enabled"),
        )?;
    }
    Ok(saved)
}

#[tauri::command]
pub async fn refresh_now(
    state: State<'_, AppState>,
) -> CommandResult<sentinel_collector::RefreshSummary> {
    result(state.collector.refresh_now().await)
}

#[tauri::command]
pub fn get_data_location(state: State<'_, AppState>) -> String {
    state.paths.data_dir.to_string_lossy().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_path_preserves_unicode_and_terminates() {
        let path = std::path::Path::new("C:\\بيانات\\sentinel.exe");
        let wide = wide_path(path);
        let text = String::from_utf16(&wide[..wide.len() - 1]).expect("valid UTF-16 path");

        assert_eq!(text, path.to_string_lossy());
        assert_eq!(*wide.last().expect("terminator"), 0);
    }
}
