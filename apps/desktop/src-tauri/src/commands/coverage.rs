use super::*;

mod specs;
mod status;

use specs::coverage_spec;
use status::read_coverage_status;

pub use status::CoverageStatus;
pub(crate) use status::coverage_statuses;

struct ToolOutput {
    status: std::process::ExitStatus,
    stdout: String,
    stderr: String,
}

fn run_fixed_tool_capture(program: &str, args: &[&str]) -> CommandResult<ToolOutput> {
    use wait_timeout::ChildExt;

    let mut command = std::process::Command::new(program);
    command
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|error| CommandError {
        code: "coverage_command_failed".into(),
        message: format!("{program} could not start: {error}"),
    })?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let stdout_reader = stdout.map(|mut stream| {
        std::thread::spawn(move || {
            let mut value = String::new();
            let _ = stream.read_to_string(&mut value);
            value
        })
    });
    let stderr_reader = stderr.map(|mut stream| {
        std::thread::spawn(move || {
            let mut value = String::new();
            let _ = stream.read_to_string(&mut value);
            value
        })
    });
    let status = match child.wait_timeout(Duration::from_secs(30)) {
        Ok(Some(status)) => status,
        Ok(None) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CommandError {
                code: "coverage_command_timeout".into(),
                message: format!("{program} did not finish within 30 seconds"),
            });
        }
        Err(error) => {
            let _ = child.kill();
            return Err(CommandError {
                code: "coverage_command_failed".into(),
                message: format!("{program} wait failed: {error}"),
            });
        }
    };
    let stdout = stdout_reader
        .and_then(|reader| reader.join().ok())
        .unwrap_or_default();
    let stderr = stderr_reader
        .and_then(|reader| reader.join().ok())
        .unwrap_or_default();
    Ok(ToolOutput {
        status,
        stdout,
        stderr,
    })
}

fn run_fixed_tool(program: &str, args: &[&str]) -> CommandResult<()> {
    let output = run_fixed_tool_capture(program, args)?;
    if !output.status.success() {
        let detail = if output.stderr.trim().is_empty() {
            output.stdout.trim()
        } else {
            output.stderr.trim()
        };
        return Err(CommandError {
            code: "coverage_command_failed".into(),
            message: format!(
                "{program} exited with {}: {}",
                output.status,
                sentinel_core::util::truncate_chars(detail, 400)
            ),
        });
    }
    Ok(())
}

fn audit_policy_backup(state: &State<'_, AppState>) -> CommandResult<String> {
    let stamp = now_utc().format("%Y%m%d-%H%M%S").to_string();
    let path = state
        .paths
        .backups_dir
        .join(format!("audit-policy-{stamp}.csv"));
    let file_arg = format!("/file:{}", path.to_string_lossy());
    run_fixed_tool("auditpol.exe", &["/backup", &file_arg])?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn get_coverage_status() -> Vec<CoverageStatus> {
    coverage_statuses()
}

#[tauri::command]
pub fn send_test_notification(app: AppHandle, state: State<'_, AppState>) -> CommandResult<i64> {
    let alert_id = result(state.storage.open_alerts(1))?
        .first()
        .map(|alert| alert.id)
        .unwrap_or(0);
    crate::notifications::show_notification(
        &app,
        &state.pending_alert,
        "Sentinel Local",
        "Test notification: click to open the latest open alert.",
        alert_id,
    )
    .map_err(|error| CommandError {
        code: "notification_failed".into(),
        message: error,
    })?;
    Ok(alert_id)
}

#[tauri::command]
pub fn list_coverage_history(
    state: State<'_, AppState>,
    limit_count: Option<i64>,
) -> CommandResult<Vec<sentinel_storage::CoverageActionHistory>> {
    result(state.storage.list_coverage_history(limit(limit_count, 50)))
}

#[tauri::command]
pub fn list_coverage_actions(
    state: State<'_, AppState>,
) -> CommandResult<Vec<sentinel_storage::CoverageAction>> {
    result(state.storage.list_coverage_actions())
}

#[tauri::command]
pub fn apply_coverage_action(
    state: State<'_, AppState>,
    action: String,
    enabled: bool,
    confirmation: String,
) -> CommandResult<sentinel_storage::CoverageAction> {
    let action = text(&action, 64)?;
    let confirmation = confirmation.trim();
    if !sentinel_windows::is_user_admin() {
        return Err(CommandError {
            code: "requires_admin".into(),
            message: "restart Sentinel Local as administrator before applying a coverage change"
                .into(),
        });
    }
    let spec = coverage_spec(&action).ok_or_else(|| CommandError {
        code: "unsupported_action".into(),
        message: "this coverage action is not supported".into(),
    })?;
    let expected = if enabled { spec.approve } else { spec.rollback };
    if confirmation != expected {
        return Err(CommandError {
            code: "confirmation_required".into(),
            message: format!("type exactly: {expected}"),
        });
    }
    let before = read_coverage_status(spec);
    let before_state = format!("{} ({})", before.state_label(), before.detail);

    if before.enabled == Some(enabled) {
        let detail = format!("no change: already {enabled}; before={before_state}");
        let history = result(state.storage.record_coverage_action(
            &action,
            enabled,
            Some(&before_state),
            Some(&before_state),
            None,
            None,
            Some(&detail),
        ))?;
        result(state.storage.audit(
            "local-user",
            "coverage.change",
            &format!("{action} enabled={enabled}; {detail}"),
        ))?;
        return Ok(sentinel_storage::CoverageAction {
            action: history.action,
            enabled: history.enabled,
            applied_at: history.applied_at,
            detail: history.detail,
        });
    }

    let backup = if spec.audit_backup {
        let path = audit_policy_backup(&state)?;
        let hash = sentinel_windows::sha256_file(std::path::Path::new(&path)).ok();
        Some((path, hash))
    } else {
        None
    };
    let args = if enabled {
        spec.enable_args
    } else {
        spec.disable_args
    };
    run_fixed_tool(spec.tool, args)?;

    let after = read_coverage_status(spec);
    let after_state = format!("{} ({})", after.state_label(), after.detail);
    let mut detail = format!("before={before_state}; after={after_state}");
    if let Some((path, hash)) = &backup {
        detail.push_str(&format!("; audit policy backup: {path}"));
        if let Some(hash) = hash {
            detail.push_str(&format!("; sha256: {hash}"));
        }
    }
    if after.enabled != Some(enabled) {
        detail.push_str("; verification mismatch");
    }

    let history = result(state.storage.record_coverage_action(
        &action,
        enabled,
        Some(&before_state),
        Some(&after_state),
        backup.as_ref().map(|(path, _)| path.as_str()),
        backup.as_ref().and_then(|(_, hash)| hash.as_deref()),
        Some(&detail),
    ))?;
    result(state.storage.audit(
        "local-user",
        "coverage.change",
        &format!("{action} enabled={enabled}; {detail}"),
    ))?;
    Ok(sentinel_storage::CoverageAction {
        action: history.action,
        enabled: history.enabled,
        applied_at: history.applied_at,
        detail: history.detail,
    })
}
