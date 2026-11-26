use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::AtomicI64;

use parking_lot::RwLock;
use sentinel_collector::Collector;
use sentinel_reports::ReportService;
use sentinel_storage::Storage;
use tauri::{Emitter, Manager};

mod commands;
mod defaults;
mod notifications;
mod state;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let paths =
                state::AppPaths::resolve(app).map_err(|error| Box::new(error) as Box<dyn Error>)?;

            let file_appender = tracing_appender::rolling::daily(&paths.logs_dir, "sentinel.log");
            let (non_blocking, log_guard) = tracing_appender::non_blocking(file_appender);
            let filter = tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,sentinel_collector=debug".into());
            let _ = tracing_subscriber::fmt()
                .with_env_filter(filter)
                .with_writer(non_blocking)
                .with_ansi(false)
                .try_init();

            let storage = Arc::new(
                Storage::open(&paths.database)
                    .map_err(|error| Box::new(error) as Box<dyn Error>)?,
            );
            let settings = storage
                .get_settings()
                .map_err(|error| Box::new(error) as Box<dyn Error>)?;
            let rules =
                state::load_rules(&paths).map_err(|error| Box::new(error) as Box<dyn Error>)?;
            let reports = Arc::new(ReportService::new(paths.reports_dir.clone()));
            let rules = Arc::new(RwLock::new(rules));
            let settings = Arc::new(RwLock::new(settings));
            let pending_alert = Arc::new(AtomicI64::new(0));

            let notification_handle = app.handle().clone();
            let pending_alert_for_notify = Arc::clone(&pending_alert);
            let notify: sentinel_collector::NotifyFn = Arc::new(move |payload| {
                if let Err(error) = notifications::show_notification(
                    &notification_handle,
                    &pending_alert_for_notify,
                    &payload.title,
                    &payload.body,
                    payload.alert_id,
                ) {
                    tracing::warn!(%error, "Windows notification could not be shown");
                }
                let _ = notification_handle.emit(
                    "alert-created",
                    serde_json::json!({
                        "alertId": payload.alert_id,
                        "severity": payload.severity,
                    }),
                );
            });

            let collector = Collector::new(
                Arc::clone(&storage),
                Arc::clone(&rules),
                Arc::clone(&settings),
                Arc::clone(&reports),
                paths.rules_dir.clone(),
                notify,
            );
            let _ = collector.reload_rules();
            let collector_for_start = Arc::clone(&collector);
            tauri::async_runtime::spawn(async move {
                collector_for_start.start();
            });

            if let Some(window) = app.get_webview_window("main") {
                let storage_on_close = Arc::clone(&storage);
                window.on_window_event(move |event| {
                    if matches!(event, tauri::WindowEvent::CloseRequested { .. })
                        && let Err(error) = storage_on_close.checkpoint_truncate()
                    {
                        tracing::warn!(%error, "WAL truncate checkpoint on close failed");
                    }
                });
            }

            app.manage(state::AppState {
                storage,
                collector,
                rules,
                settings,
                reports,
                paths,
                pending_alert,
                _log_guard: log_guard,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap,
            commands::take_pending_notification_alert,
            commands::get_overview,
            commands::list_processes,
            commands::get_process,
            commands::hash_process,
            commands::verify_process_signature,
            commands::list_network,
            commands::list_services,
            commands::list_startup,
            commands::list_tasks,
            commands::list_drivers,
            commands::list_events,
            commands::list_event_kinds,
            commands::get_event_record,
            commands::list_alerts,
            commands::get_alert,
            commands::update_alert_status,
            commands::add_alert_note,
            commands::note_alert,
            commands::list_investigations,
            commands::get_health,
            commands::get_system,
            commands::get_settings,
            commands::restart_as_admin,
            commands::update_settings,
            commands::set_monitoring,
            commands::reload_rules,
            commands::get_rules,
            commands::set_rule_enabled,
            commands::list_coverage_actions,
            commands::send_test_notification,
            commands::get_coverage_status,
            commands::list_coverage_history,
            commands::apply_coverage_action,
            commands::refresh_now,
            commands::get_baseline,
            commands::approve_baseline_item,
            commands::list_trusted_items,
            commands::list_reports,
            commands::generate_report,
            commands::read_report,
            commands::preview_alert_export,
            commands::save_alert_export,
            commands::backup_database,
            commands::list_backups,
            commands::restore_backup,
            commands::get_audit_log,
            commands::export_diagnostics,
            commands::get_data_location,
        ])
        .run(tauri::generate_context!())
        .expect("Sentinel Local failed to start");
}
