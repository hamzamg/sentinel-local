use std::sync::Arc;
use std::time::Duration;

use sentinel_core::model::{EventRecord, HealthState};
use sentinel_core::time::now_utc;
use sentinel_normalizer::{event_to_fact, normalize_xml};
use sentinel_storage::Storage;

use crate::snapshots::error_note;
use crate::{COVERAGE_EVENTLOG, Collector, blocking, source_state};

const CHANNELS: &[&str] = &[
    "System",
    "Application",
    "Microsoft-Windows-Windows Defender/Operational",
    "Microsoft-Windows-PowerShell/Operational",
    "Microsoft-Windows-WMI-Activity/Operational",
    "Microsoft-Windows-TaskScheduler/Operational",
    "Security",
    "Microsoft-Windows-Sysmon/Operational",
];

impl Collector {
    pub(crate) fn spawn_event_log_tasks(self: &Arc<Self>) {
        for &channel in CHANNELS {
            let collector = Arc::clone(self);
            let name = channel.to_string();
            tokio::spawn(async move {
                collector.event_channel_loop(name).await;
            });
        }
    }

    async fn event_channel_loop(self: Arc<Self>, channel: String) {
        let source = format!("eventlog:{channel}");
        loop {
            if !self.running.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
            let settings = self.settings.read().clone();
            if !settings.monitoring_enabled {
                tokio::time::sleep(Duration::from_secs(5)).await;
                continue;
            }
            if channel == sentinel_sysmon::SYSMON_CHANNEL && !self.sysmon_present() {
                let _ = self.storage.mark_health(
                    &source,
                    HealthState::Unavailable,
                    Some("Sysmon is not installed or its service is not present."),
                    "No Sysmon events are available. The application does not install Sysmon.",
                );
                tokio::time::sleep(Duration::from_secs(300)).await;
                continue;
            }
            if matches!(sentinel_eventlog::channel_enabled(&channel), Some(false)) {
                let _ = self.storage.mark_health(
                    &source,
                    HealthState::Disabled,
                    Some("event channel is disabled"),
                    "The channel is disabled. The application does not enable event channels.",
                );
                tokio::time::sleep(Duration::from_secs(300)).await;
                continue;
            }

            let checkpoint = self.storage.get_checkpoint(&channel).ok().flatten();
            let checkpoint_id = checkpoint
                .as_ref()
                .and_then(|value| value.checkpoint.as_ref())
                .and_then(|value| value.parse::<i64>().ok());
            let initial = checkpoint_id.is_none();
            let channel_for_read = channel.clone();
            let read = if let Some(after) = checkpoint_id {
                blocking(move || sentinel_eventlog::read_after(&channel_for_read, after, 100)).await
            } else {
                blocking(move || sentinel_eventlog::read_latest(&channel_for_read, 50)).await
            };

            match read {
                Ok(batch) => {
                    let mut inserted = 0u64;
                    let mut normalization_errors = 0u64;
                    for raw in &batch.events {
                        match normalize_xml(&raw.xml, &channel) {
                            Ok(Some(event)) => {
                                let is_new = self.storage.insert_event(&event).unwrap_or(false);
                                if is_new {
                                    inserted += 1;
                                    if !initial {
                                        self.emit(event_to_fact(&event));
                                    }
                                }
                            }
                            Ok(None) => normalization_errors += 1,
                            Err(_) => normalization_errors += 1,
                        }
                    }
                    if let Some(newest) = batch.newest_record_id {
                        let _ = self.storage.set_checkpoint(
                            &channel,
                            &newest.to_string(),
                            HealthState::Healthy,
                            None,
                        );
                    }

                    let mut gap = false;
                    if !initial
                        && batch.events.is_empty()
                        && let Some(previous) = checkpoint_id
                    {
                        let channel_for_latest = channel.clone();
                        if let Ok(latest) =
                            blocking(move || sentinel_eventlog::read_latest(&channel_for_latest, 1))
                                .await
                            && let Some(newest) = latest.newest_record_id
                            && newest < previous
                        {
                            gap = true;
                            let detail = format!(
                                "checkpoint {previous} is ahead of newest record {newest}; log may have been cleared or rolled back"
                            );
                            let _ = self.storage.record_gap(&channel, &detail);
                            let _ = self.storage.set_checkpoint(
                                &channel,
                                &newest.to_string(),
                                HealthState::Degraded,
                                Some(&detail),
                            );
                        }
                    }

                    let state = if gap || normalization_errors > 0 {
                        HealthState::Degraded
                    } else {
                        HealthState::Healthy
                    };
                    let note = if normalization_errors > 0 {
                        format!(
                            "{COVERAGE_EVENTLOG} {normalization_errors} record(s) could not be normalized and were counted; checkpoint advanced."
                        )
                    } else {
                        format!("{COVERAGE_EVENTLOG} {inserted} new record(s) stored.")
                    };
                    let _ = self.storage.mark_health(
                        &source,
                        state,
                        if gap {
                            Some("event record gap detected")
                        } else if normalization_errors > 0 {
                            Some("some event records could not be normalized")
                        } else {
                            None
                        },
                        &note,
                    );
                    let sleep_for = Duration::from_secs(settings.event_poll_seconds.max(2));
                    tokio::time::sleep(sleep_for).await;
                }
                Err(error) => {
                    let state = if error.to_string().to_ascii_lowercase().contains("disabled") {
                        HealthState::Disabled
                    } else {
                        source_state(&error)
                    };
                    let _ = self.storage.mark_health(
                        &source,
                        state,
                        Some(&error.to_string()),
                        &format!("{COVERAGE_EVENTLOG} {}", error_note(&error)),
                    );
                    let sleep_for = match state {
                        HealthState::Unauthorized
                        | HealthState::Disabled
                        | HealthState::Unavailable => Duration::from_secs(300),
                        _ => Duration::from_secs(15),
                    };
                    tokio::time::sleep(sleep_for).await;
                }
            }
        }
    }

    /// Used by the manual refresh command. It reads a bounded batch and does not
    /// change any channel configuration.
    pub async fn refresh_event_logs(&self) -> Result<u64, sentinel_core::SentinelError> {
        let mut stored = 0u64;
        for &channel in CHANNELS {
            if channel == sentinel_sysmon::SYSMON_CHANNEL && !self.sysmon_present() {
                continue;
            }
            let checkpoint = self.storage.get_checkpoint(channel).ok().flatten();
            let checkpoint_id = checkpoint
                .as_ref()
                .and_then(|value| value.checkpoint.as_ref())
                .and_then(|value| value.parse::<i64>().ok());
            let channel_owned = channel.to_string();
            let batch = match checkpoint_id {
                Some(after) => {
                    blocking(move || sentinel_eventlog::read_after(&channel_owned, after, 100))
                        .await?
                }
                None => {
                    blocking(move || sentinel_eventlog::read_latest(&channel_owned, 20)).await?
                }
            };
            for raw in &batch.events {
                if let Ok(Some(event)) = normalize_xml(&raw.xml, channel)
                    && self.storage.insert_event(&event)?
                {
                    stored += 1;
                    if checkpoint_id.is_some() {
                        self.emit(event_to_fact(&event));
                    }
                }
            }
            if let Some(newest) = batch.newest_record_id {
                self.storage.set_checkpoint(
                    channel,
                    &newest.to_string(),
                    HealthState::Healthy,
                    None,
                )?;
            }
        }
        Ok(stored)
    }
}

#[allow(dead_code)]
fn _event_count(events: &[EventRecord]) -> usize {
    events.len()
}

#[allow(dead_code)]
fn _storage(_: &Storage) {}

#[allow(dead_code)]
fn _now() -> chrono::DateTime<chrono::Utc> {
    now_utc()
}
