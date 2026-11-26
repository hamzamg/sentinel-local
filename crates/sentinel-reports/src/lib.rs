#![forbid(unsafe_code)]

//! Local daily and weekly reports in Markdown and JSON.
//!
//! Reports contain redacted telemetry only. They are written atomically under
//! the application data directory and recorded in SQLite.

use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDate, Utc};
use sentinel_core::Result;
use sentinel_core::model::{ReportEntry, Severity, SourceHealth};
use sentinel_core::time::{iso_week_label, local_day_bounds_utc, local_week_bounds_utc, now_utc};
use sentinel_storage::{ReportData, Storage};

pub struct ReportService {
    root: PathBuf,
}

impl ReportService {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn generate_daily(&self, storage: &Storage, date: NaiveDate) -> Result<ReportEntry> {
        let (from, to) = local_day_bounds_utc(date);
        let data = storage.report_data(from, to)?;
        let period = date.format("%Y-%m-%d").to_string();
        let kind = "daily";
        let directory = self.root.join("daily");
        std::fs::create_dir_all(&directory)?;
        let markdown = daily_markdown(&period, &data, None);
        let json = report_json(kind, &period, &data, None)?;
        let md_path = directory.join(format!("{period}.md"));
        let json_path = directory.join(format!("{period}.json"));
        write_atomic(&md_path, markdown.as_bytes())?;
        write_atomic(&json_path, json.as_bytes())?;
        storage.record_report_run(kind, &period, &md_path.to_string_lossy())?;
        Ok(ReportEntry {
            kind: kind.to_string(),
            period,
            path: md_path.to_string_lossy().to_string(),
            title: "Daily security report".to_string(),
            generated_at: data.generated_at,
            size_bytes: std::fs::metadata(&md_path)
                .map(|meta| meta.len())
                .unwrap_or(0),
        })
    }

    pub fn generate_weekly(&self, storage: &Storage, date: NaiveDate) -> Result<ReportEntry> {
        let (from, to) = local_week_bounds_utc(date);
        let data = storage.report_data(from, to)?;
        let previous_from = from - chrono::Duration::days(7);
        let previous = storage.report_data(previous_from, from).ok();
        let period = iso_week_label(date);
        let kind = "weekly";
        let directory = self.root.join("weekly");
        std::fs::create_dir_all(&directory)?;
        let markdown = weekly_markdown(&period, &data, previous.as_ref());
        let json = report_json(kind, &period, &data, previous.as_ref())?;
        let md_path = directory.join(format!("{period}.md"));
        let json_path = directory.join(format!("{period}.json"));
        write_atomic(&md_path, markdown.as_bytes())?;
        write_atomic(&json_path, json.as_bytes())?;
        storage.record_report_run(kind, &period, &md_path.to_string_lossy())?;
        Ok(ReportEntry {
            kind: kind.to_string(),
            period,
            path: md_path.to_string_lossy().to_string(),
            title: "Weekly security report".to_string(),
            generated_at: data.generated_at,
            size_bytes: std::fs::metadata(&md_path)
                .map(|meta| meta.len())
                .unwrap_or(0),
        })
    }

    pub fn ensure_due(&self, storage: &Storage, now: DateTime<Utc>) -> Result<Vec<ReportEntry>> {
        let local_date = now.with_timezone(&chrono::Local).date_naive();
        let mut generated = Vec::new();
        if storage.get_settings()?.reports_enabled {
            // Today's report is a live daily rollup and is refreshed on each
            // scheduler check. The report is keyed by the current period, so
            // it replaces only today's snapshot, never an earlier day.
            generated.push(self.generate_daily(storage, local_date)?);
            let week_period = iso_week_label(local_date);
            if !storage.has_report_run("weekly", &week_period)? {
                generated.push(self.generate_weekly(storage, local_date)?);
            }
        }
        Ok(generated)
    }

    pub fn list_reports(&self) -> Result<Vec<ReportEntry>> {
        let mut entries = Vec::new();
        for (kind, folder) in [("daily", "daily"), ("weekly", "weekly")] {
            let directory = self.root.join(folder);
            let Ok(read_dir) = std::fs::read_dir(&directory) else {
                continue;
            };
            for file in read_dir.flatten() {
                let path = file.path();
                if path.extension().and_then(|value| value.to_str()) != Some("md") {
                    continue;
                }
                let period = path
                    .file_stem()
                    .and_then(|value| value.to_str())
                    .unwrap_or("unknown")
                    .to_string();
                let metadata = file.metadata().ok();
                let generated_at = metadata
                    .as_ref()
                    .and_then(|meta| meta.modified().ok())
                    .map(DateTime::<Utc>::from)
                    .unwrap_or_else(now_utc);
                entries.push(ReportEntry {
                    kind: kind.to_string(),
                    period: period.clone(),
                    path: path.to_string_lossy().to_string(),
                    title: if kind == "daily" {
                        format!("Daily report {period}")
                    } else {
                        format!("Weekly report {period}")
                    },
                    generated_at,
                    size_bytes: metadata.map(|meta| meta.len()).unwrap_or(0),
                });
            }
        }
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.generated_at));
        Ok(entries)
    }
}

fn daily_markdown(period: &str, data: &ReportData, previous: Option<&ReportData>) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Sentinel Local — Daily Report {period}\n\n"));
    out.push_str("> Observational local report. A finding is not proof of compromise. Review evidence and context before drawing conclusions.\n\n");
    out.push_str(&format!(
        "**Window (UTC):** {} → {}\n\n",
        data.from.to_rfc3339(),
        data.to.to_rfc3339()
    ));
    out.push_str("## Monitoring health\n\n");
    out.push_str(&format!(
        "- Event gaps recorded: {}\n- Dropped queue events: {}\n- Baseline: {}\n\n",
        data.gaps,
        data.dropped_events,
        data.baseline
            .as_ref()
            .map(|baseline| format!(
                "v{} / {} ({} unreviewed)",
                baseline.version, baseline.status, baseline.unreviewed_count
            ))
            .unwrap_or_else(|| "not created".to_string())
    ));

    out.push_str("## Defender (observed)\n\n");
    if let Some(defender) = &data.defender {
        out.push_str(&format!(
            "- Running mode: {}\n- Real-time protection: {}\n- Antivirus: {}\n- Signature age: {} days\n- Recent detection records: {}\n\n",
            defender.running_mode,
            yes_no(defender.real_time_protection_enabled),
            yes_no(defender.antivirus_enabled),
            defender.signature_age_days,
            defender.detections_count
        ));
    } else {
        out.push_str("_Defender status was not collected._\n\n");
    }

    out.push_str("## Firewall profiles (observed)\n\n");
    if data.firewalls.is_empty() {
        out.push_str("_No firewall snapshot available._\n\n");
    } else {
        for profile in &data.firewalls {
            out.push_str(&format!(
                "- {}: {}\n",
                profile.name,
                if profile.enabled {
                    "enabled"
                } else {
                    "disabled"
                }
            ));
        }
        out.push('\n');
    }

    out.push_str("## Activity\n\n");
    out.push_str(&format!(
        "- New process observations: {}\n- Normalized events: {}\n- New network endpoints: {}\n- Services: {} total / {} new\n- Scheduled tasks: {} total / {} new\n- Startup entries: {} total / {} new\n- Drivers: {} total / {} new\n\n",
        data.processes_observed,
        data.events_observed,
        data.connections_observed,
        data.total_services,
        data.new_services,
        data.total_tasks,
        data.new_tasks,
        data.total_startup,
        data.new_startup,
        data.total_drivers,
        data.new_drivers
    ));

    out.push_str("## Alerts\n\n");
    out.push_str(&format!(
        "Critical: {} · High: {} · Medium: {} · Low: {} · Informational: {}\n\n",
        data.alert_counts.critical,
        data.alert_counts.high,
        data.alert_counts.medium,
        data.alert_counts.low,
        data.alert_counts.informational
    ));
    if data.alerts.is_empty() {
        out.push_str("_No alerts in this period._\n\n");
    } else {
        out.push_str(
            "| Severity | Status | Rule | Title | Last seen (UTC) |\n|---|---|---|---|---|\n",
        );
        for alert in data.alerts.iter().take(100) {
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                alert.severity.as_str(),
                alert.status.as_str(),
                alert.rule_id,
                escape_table(&alert.title),
                alert.last_seen.to_rfc3339()
            ));
        }
        out.push('\n');
    }

    if !data.top_rules.is_empty() {
        out.push_str("## Top rules\n\n");
        for (rule, count) in &data.top_rules {
            out.push_str(&format!("- {rule}: {count}\n"));
        }
        out.push('\n');
    }

    if let Some(previous) = previous {
        out.push_str("## Compared with the previous period\n\n");
        out.push_str(&format!(
            "- Events: {} → {} ({:+})\n- Alerts: {} → {} ({:+})\n- New processes: {} → {} ({:+})\n\n",
            previous.events_observed,
            data.events_observed,
            data.events_observed - previous.events_observed,
            previous.alerts.len(),
            data.alerts.len(),
            data.alerts.len() as i64 - previous.alerts.len() as i64,
            previous.processes_observed,
            data.processes_observed,
            data.processes_observed - previous.processes_observed
        ));
    }

    out.push_str("## Source health\n\n");
    out.push_str("| Source | State | Last success (UTC) | Coverage note |\n|---|---|---|---|\n");
    for health in &data.health {
        out.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            escape_table(&health.source),
            health.state.as_str(),
            health
                .last_success
                .map(|value| value.to_rfc3339())
                .unwrap_or_else(|| "never".to_string()),
            escape_table(&health.coverage_note)
        ));
    }
    out.push('\n');
    out.push_str("## Data limitations\n\n");
    out.push_str("- Snapshot polling can miss processes and connections shorter than the collection interval.\n");
    out.push_str("- Without Sysmon, process-create, network-connect and registry events are not available.\n");
    out.push_str("- The Security log requires elevation or Event Log Readers membership.\n");
    out.push_str("- This report does not prove that the endpoint is compromised or clean.\n");
    out
}

fn weekly_markdown(period: &str, data: &ReportData, previous: Option<&ReportData>) -> String {
    let mut out = daily_markdown(period, data, previous);
    out = out.replace(
        "# Sentinel Local — Daily Report",
        "# Sentinel Local — Weekly Report",
    );
    out.push_str("\n## Weekly comparison notes\n\n");
    if let Some(previous) = previous {
        out.push_str(&format!(
            "- Previous window events: {}\n- Current window events: {}\n- Alert delta: {:+}\n",
            previous.events_observed,
            data.events_observed,
            data.alerts.len() as i64 - previous.alerts.len() as i64
        ));
        out.push_str("- A change in counts is not a trend claim; compare rule-level evidence and known admin activity.\n");
    } else {
        out.push_str("- No previous-week data was available for comparison.\n");
    }
    out
}

fn report_json(
    kind: &str,
    period: &str,
    data: &ReportData,
    previous: Option<&ReportData>,
) -> Result<String> {
    let value = serde_json::json!({
        "schemaVersion": "1.0",
        "reportType": kind,
        "period": period,
        "generatedAt": data.generated_at,
        "readOnly": true,
        "disclaimer": "Observational report. A finding is not proof of compromise.",
        "data": data,
        "previousPeriod": previous.map(|previous| serde_json::json!({
            "eventsObserved": previous.events_observed,
            "alerts": previous.alerts.len(),
            "processesObserved": previous.processes_observed,
        })),
    });
    Ok(serde_json::to_string_pretty(&value)?)
}

fn yes_no(value: bool) -> &'static str {
    if value { "enabled" } else { "disabled" }
}

fn escape_table(value: &str) -> String {
    value.replace('|', "\\|").replace('\n', " ")
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let temporary = path.with_extension(format!(
        "{}.tmp",
        path.extension()
            .and_then(|value| value.to_str())
            .unwrap_or("tmp")
    ));
    std::fs::write(&temporary, bytes)?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    std::fs::rename(&temporary, path)?;
    Ok(())
}

/// Small helper for severity ordering in report UI filters.
pub fn severity_order(value: Severity) -> u8 {
    value.rank()
}

pub fn source_health_summary(health: &[SourceHealth]) -> (usize, usize) {
    let healthy = health
        .iter()
        .filter(|item| item.state == sentinel_core::model::HealthState::Healthy)
        .count();
    (healthy, health.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_report_window_is_local_day() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 24).expect("valid date");
        let (from, to) = local_day_bounds_utc(date);
        assert!(to > from);
        assert_eq!((to - from).num_hours(), 24);
    }

    #[test]
    fn atomic_write_replaces_existing_file() {
        let directory = tempfile::tempdir().expect("tempdir");
        let path = directory.path().join("report.md");
        write_atomic(&path, b"one").expect("first write");
        write_atomic(&path, b"two").expect("second write");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "two");
    }
}
