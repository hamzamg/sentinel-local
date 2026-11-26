use std::sync::Arc;

use sentinel_core::Result;
use sentinel_core::model::{Fact, HealthState};
use sentinel_core::time::now_utc;
use sentinel_rules::EvalContext;
use tokio::sync::mpsc;

use crate::Collector;
use crate::snapshots::notification_for;

impl Collector {
    pub(crate) async fn ingest_loop(self: Arc<Self>, mut receiver: mpsc::Receiver<Fact>) {
        while let Some(fact) = receiver.recv().await {
            if let Err(error) = self.process_fact(&fact) {
                let _ = self.storage.mark_health(
                    "ingest",
                    HealthState::Error,
                    Some(&error.to_string()),
                    "A fact could not be persisted or evaluated; it was counted as an ingestion error.",
                );
                tracing::warn!(%error, kind = %fact.kind, "fact ingestion failed");
            }
        }
    }

    fn process_fact(&self, fact: &Fact) -> Result<()> {
        let trusted = self.trusted_for_fact(fact)?;
        let window_start = fact.timestamp - chrono::Duration::hours(2);
        let history = self
            .storage
            .events_for_entity(&fact.entity_key, window_start, &[])?;
        let account_event_count = if fact.kind == "logon_failed" {
            fact.account
                .as_deref()
                .map(|account| {
                    self.storage.count_events_for_account(
                        "logon_failed",
                        account,
                        fact.timestamp - chrono::Duration::minutes(10),
                    )
                })
                .transpose()?
                .unwrap_or(0)
        } else {
            0
        };
        let context = EvalContext {
            sysmon_present: self.sysmon_present(),
            trusted,
            history,
            account_event_count,
        };
        let hits = {
            let rules = self.rules.read();
            rules.evaluate(fact, &context)
        };
        let settings = self.settings.read().clone();
        for hit in hits {
            let recent = self
                .storage
                .count_open_alerts_for_rule(&hit.rule_id, now_utc() - chrono::Duration::hours(1))?;
            if recent >= 20 {
                tracing::warn!(rule = %hit.rule_id, "rule rate limit reached; alert suppressed");
                continue;
            }
            let draft = sentinel_alerts::draft_from_hit(&hit);
            let (alert, created) = self.storage.upsert_alert_with_created(&draft)?;
            if created
                && settings.notifications_enabled
                && sentinel_alerts::should_notify(hit.severity, settings.notification_min_severity)
            {
                let body = sentinel_alerts::notification_body(&hit);
                (self.notify)(notification_for(alert.id, &hit.title, &body, hit.severity));
            }
        }
        // Event-log and Sysmon records are already persisted by their
        // collectors. Only snapshot-derived facts need a second timeline row.
        if !matches!(fact.source.as_str(), "eventlog" | "security-log" | "sysmon") {
            self.storage.insert_fact(fact)?;
        }
        Ok(())
    }

    fn trusted_for_fact(&self, fact: &Fact) -> Result<bool> {
        let (item_type, item_key) = match fact.source.as_str() {
            "service" => (
                "service",
                fact.details
                    .get("service_name")
                    .cloned()
                    .unwrap_or_default(),
            ),
            "task" => (
                "task",
                fact.details.get("task_key").cloned().unwrap_or_default(),
            ),
            "startup" => (
                "startup",
                fact.details.get("entry_key").cloned().unwrap_or_default(),
            ),
            "driver" => (
                "driver",
                fact.details.get("driver_name").cloned().unwrap_or_default(),
            ),
            "process" => {
                let path = fact.image_path.as_deref().unwrap_or("");
                (
                    "process",
                    format!(
                        "{}|{}",
                        fact.display_name.to_ascii_lowercase(),
                        sentinel_core::paths::normalize_path(path)
                    ),
                )
            }
            "network" => {
                let Some(path) = fact.image_path.as_deref() else {
                    return Ok(false);
                };
                let name = path
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                (
                    "process",
                    format!("{}|{}", name, sentinel_core::paths::normalize_path(path)),
                )
            }
            _ => return Ok(false),
        };
        if item_type.is_empty() || item_key.trim().is_empty() {
            return Ok(false);
        }
        self.storage.is_trusted(item_type, &item_key)
    }
}
