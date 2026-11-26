use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use tauri::{AppHandle, Emitter, Manager};
use tauri_winrt_notification::Toast;

fn build_toast(
    app_id: &str,
    title: &str,
    body: &str,
    alert_id: i64,
    app: &AppHandle,
    pending: &Arc<AtomicI64>,
) -> Toast {
    let app_handle = app.clone();
    let pending = Arc::clone(pending);
    Toast::new(app_id)
        .title(title)
        .text1(body)
        .on_activated(move |_| {
            tracing::info!(alert_id, "Windows toast body clicked");
            if alert_id > 0 {
                pending.store(alert_id, Ordering::SeqCst);
            }
            if let Some(window) = app_handle.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
            if alert_id > 0 {
                let _ = app_handle.emit("notification-clicked", alert_id);
            }
            Ok(())
        })
}

/// Show a Windows toast without relying on a registered custom AUMID. In
/// development, the PowerShell AUMID is used because only installed apps have
/// the application identity registered. In release, the app identifier is
/// attempted first and PowerShell is used as a visible fallback.
pub fn show_notification(
    app: &AppHandle,
    pending: &Arc<AtomicI64>,
    title: &str,
    body: &str,
    alert_id: i64,
) -> Result<(), String> {
    let app_id = app.config().identifier.clone();
    let primary = if cfg!(debug_assertions) {
        Toast::POWERSHELL_APP_ID
    } else {
        app_id.as_str()
    };
    match build_toast(primary, title, body, alert_id, app, pending).show() {
        Ok(()) => Ok(()),
        Err(error) if primary != Toast::POWERSHELL_APP_ID => {
            tracing::warn!(%error, "application toast failed; trying PowerShell AUMID");
            build_toast(
                Toast::POWERSHELL_APP_ID,
                title,
                body,
                alert_id,
                app,
                pending,
            )
            .show()
            .map_err(|error| error.to_string())
        }
        Err(error) => Err(error.to_string()),
    }
}
