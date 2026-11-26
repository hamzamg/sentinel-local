use chrono::{DateTime, Utc};
use rusqlite::{Row, params};
use sentinel_core::model::{
    Alert, AlertDraft, AlertEvidence, AlertStatus, Confidence, ScoreContribution, Severity,
};
use sentinel_core::time::{now_utc, parse_db_time, to_db_time};
use sentinel_core::{Result, SentinelError};
use serde::{Deserialize, Serialize};

use crate::{Storage, db_error, json_string, json_value};

mod queries;

const DEDUP_WINDOW_HOURS: i64 = 6;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AlertFilter {
    pub severity: Option<String>,
    pub status: Option<String>,
    pub rule_id: Option<String>,
    pub search: Option<String>,
    pub since: Option<DateTime<Utc>>,
    pub limit: i64,
    pub offset: i64,
}

impl Storage {
    /// Insert a new alert or update an open alert with the same dedup key.
    /// Repeats inside six hours update evidence rather than duplicating alerts.
    pub fn upsert_alert(&self, draft: &AlertDraft) -> Result<Alert> {
        self.upsert_alert_with_created(draft)
            .map(|(alert, _)| alert)
    }

    pub fn upsert_alert_with_created(&self, draft: &AlertDraft) -> Result<(Alert, bool)> {
        let now = now_utc();
        let window_start = now - chrono::Duration::hours(DEDUP_WINDOW_HOURS);
        let conn = self.conn.lock();
        let existing_id: Option<(i64, String, String, i64, i64)> = conn
            .query_row(
                "SELECT id, severity, status, score, evidence_count FROM alerts
                 WHERE dedup_key = ?1 AND status IN ('new','acknowledged','investigating')
                   AND last_seen >= ?2
                 ORDER BY last_seen DESC LIMIT 1",
                params![draft.dedup_key, to_db_time(window_start)],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .optional()
            .map_err(db_error)?;

        let created = existing_id.is_none();
        let alert_id = if let Some((id, old_severity, _status, old_score, _count)) = existing_id {
            let severity = if draft.severity.rank() > Severity::from_str_lossy(&old_severity).rank()
            {
                draft.severity.as_str().to_string()
            } else {
                old_severity
            };
            let score = i64::from(draft.score.max(old_score.max(0) as u8));
            conn.execute(
                "UPDATE alerts SET last_seen = ?2, severity = ?3, score = ?4, updated_at = ?5,
                    summary = ?6, why_flagged = ?7, confidence = ?8
                 WHERE id = ?1",
                params![
                    id,
                    to_db_time(draft.last_seen.max(now)),
                    severity,
                    score,
                    to_db_time(now),
                    draft.summary,
                    draft.why_flagged,
                    draft.confidence.as_str(),
                ],
            )
            .map_err(db_error)?;
            insert_evidence(&conn, id, &draft.evidence)?;
            refresh_evidence_count(&conn, id)?;
            id
        } else {
            conn.execute(
                "INSERT INTO alerts (
                    dedup_key, rule_id, rule_version, rule_name, title, severity, confidence,
                    score, status, summary, why_flagged, false_positive_notes,
                    investigation_steps_json, mitre_attack_json, entity_key, first_seen, last_seen,
                    evidence_count, notes, score_contributions_json, created_at, updated_at
                ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'new',?9,?10,?11,?12,?13,?14,?15,?16,0,'',?17,?18,?18)",
                params![
                    draft.dedup_key,
                    draft.rule_id,
                    draft.rule_version,
                    draft.rule_name,
                    draft.title,
                    draft.severity.as_str(),
                    draft.confidence.as_str(),
                    draft.score,
                    draft.summary,
                    draft.why_flagged,
                    draft.false_positive_notes,
                    json_string(&draft.investigation_steps)?,
                    json_string(&draft.mitre_attack)?,
                    draft.entity_key,
                    to_db_time(draft.first_seen),
                    to_db_time(draft.last_seen.max(now)),
                    json_string(&draft.score_contributions)?,
                    to_db_time(now),
                ],
            )
            .map_err(db_error)?;
            let id = conn.last_insert_rowid();
            insert_evidence(&conn, id, &draft.evidence)?;
            refresh_evidence_count(&conn, id)?;
            id
        };
        drop(conn);
        Ok((self.get_alert(alert_id)?, created))
    }

    pub fn get_alert(&self, id: i64) -> Result<Alert> {
        let conn = self.conn.lock();
        let mut alert = conn
            .query_row(
                "SELECT id, dedup_key, rule_id, rule_version, rule_name, title, severity, confidence,
                        score, status, summary, why_flagged, false_positive_notes,
                        investigation_steps_json, mitre_attack_json, entity_key, first_seen,
                        last_seen, evidence_count, notes, score_contributions_json, created_at,
                        updated_at
                 FROM alerts WHERE id = ?1",
                [id],
                map_alert,
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => {
                    SentinelError::NotFound(format!("alert {id}"))
                }
                other => db_error(other),
            })?;
        let mut statement = conn
            .prepare(
                "SELECT evidence_key, kind, summary, observed_at, ref_id, payload_json
                 FROM alert_evidence WHERE alert_id = ?1 ORDER BY observed_at ASC, id ASC",
            )
            .map_err(db_error)?;
        let rows = statement.query_map([id], map_evidence).map_err(db_error)?;
        alert.evidence = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(db_error)?;
        alert.evidence_count = alert.evidence.len() as i64;
        Ok(alert)
    }

    pub fn update_alert_status(
        &self,
        id: i64,
        status: AlertStatus,
        note: Option<&str>,
        actor: &str,
    ) -> Result<Alert> {
        let now = to_db_time(now_utc());
        let conn = self.conn.lock();
        let existing: Option<(String, String)> = conn
            .query_row(
                "SELECT status, notes FROM alerts WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(db_error)?;
        let Some((previous, existing_notes)) = existing else {
            return Err(SentinelError::NotFound(format!("alert {id}")));
        };
        let notes = match note.map(str::trim).filter(|value| !value.is_empty()) {
            Some(addition) => {
                let addition = sentinel_core::util::truncate_chars(addition, 2_000);
                if existing_notes.is_empty() {
                    addition
                } else {
                    format!("{existing_notes}\n{addition}")
                }
            }
            None => existing_notes,
        };
        conn.execute(
            "UPDATE alerts SET status = ?2, notes = ?3, updated_at = ?4 WHERE id = ?1",
            params![id, status.as_str(), notes, now],
        )
        .map_err(db_error)?;
        conn.execute(
            "INSERT INTO audit_log (timestamp, actor, action, detail) VALUES (?1, ?2, ?3, ?4)",
            params![
                now,
                actor,
                "alert.status",
                format!("alert {id}: {previous} -> {}", status.as_str())
            ],
        )
        .map_err(db_error)?;
        drop(conn);
        self.get_alert(id)
    }

    pub fn add_alert_note(&self, id: i64, note: &str, actor: &str) -> Result<Alert> {
        let note = sentinel_core::util::truncate_chars(note.trim(), 2_000);
        if note.is_empty() {
            return Err(SentinelError::Validation("note must not be empty".into()));
        }
        let conn = self.conn.lock();
        let existing: Option<String> = conn
            .query_row("SELECT notes FROM alerts WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(db_error)?;
        let Some(existing) = existing else {
            return Err(SentinelError::NotFound(format!("alert {id}")));
        };
        let notes = if existing.is_empty() {
            note
        } else {
            format!("{existing}\n{note}")
        };
        let now = to_db_time(now_utc());
        conn.execute(
            "UPDATE alerts SET notes = ?2, updated_at = ?3 WHERE id = ?1",
            params![id, notes, now],
        )
        .map_err(db_error)?;
        conn.execute(
            "INSERT INTO audit_log (timestamp, actor, action, detail) VALUES (?1, ?2, 'alert.note', ?3)",
            params![now, actor, format!("alert {id} note added")],
        )
        .map_err(db_error)?;
        drop(conn);
        self.get_alert(id)
    }
}

fn insert_evidence(
    conn: &rusqlite::Connection,
    alert_id: i64,
    evidence: &[AlertEvidence],
) -> Result<()> {
    for item in evidence {
        conn.execute(
            "INSERT OR IGNORE INTO alert_evidence (
                alert_id, evidence_key, kind, summary, observed_at, ref_id, payload_json
             ) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                alert_id,
                item.evidence_key,
                item.kind,
                item.summary,
                to_db_time(item.observed_at),
                item.ref_id,
                json_string(&item.details)?,
            ],
        )
        .map_err(db_error)?;
    }
    Ok(())
}

fn refresh_evidence_count(conn: &rusqlite::Connection, alert_id: i64) -> Result<()> {
    conn.execute(
        "UPDATE alerts SET evidence_count = (SELECT COUNT(*) FROM alert_evidence WHERE alert_id = ?1)
         WHERE id = ?1",
        [alert_id],
    )
    .map_err(db_error)?;
    Ok(())
}

fn map_alert(row: &Row<'_>) -> rusqlite::Result<Alert> {
    let investigations: String = row.get(13)?;
    let mitre: String = row.get(14)?;
    let contributions: String = row.get(20)?;
    Ok(Alert {
        id: row.get(0)?,
        dedup_key: row.get(1)?,
        rule_id: row.get(2)?,
        rule_version: row.get(3)?,
        rule_name: row.get(4)?,
        title: row.get(5)?,
        severity: Severity::from_str_lossy(&row.get::<_, String>(6)?),
        confidence: Confidence::from_str_lossy(&row.get::<_, String>(7)?),
        score: row.get::<_, i64>(8)?.clamp(0, 100) as u8,
        status: AlertStatus::from_str_lossy(&row.get::<_, String>(9)?).unwrap_or(AlertStatus::New),
        summary: row.get(10)?,
        why_flagged: row.get(11)?,
        false_positive_notes: row.get(12)?,
        investigation_steps: json_value(&investigations).unwrap_or_default(),
        mitre_attack: json_value(&mitre).unwrap_or_default(),
        entity_key: row.get(15)?,
        first_seen: parse_db_time(&row.get::<_, String>(16)?).unwrap_or_else(now_utc),
        last_seen: parse_db_time(&row.get::<_, String>(17)?).unwrap_or_else(now_utc),
        evidence_count: row.get(18)?,
        notes: row.get(19)?,
        score_contributions: json_value::<Vec<ScoreContribution>>(&contributions)
            .unwrap_or_default(),
        evidence: Vec::new(),
        created_at: parse_db_time(&row.get::<_, String>(21)?).unwrap_or_else(now_utc),
        updated_at: parse_db_time(&row.get::<_, String>(22)?).unwrap_or_else(now_utc),
    })
}

fn map_evidence(row: &Row<'_>) -> rusqlite::Result<AlertEvidence> {
    let payload: String = row.get(5)?;
    Ok(AlertEvidence {
        evidence_key: row.get(0)?,
        kind: row.get(1)?,
        summary: row.get(2)?,
        observed_at: parse_db_time(&row.get::<_, String>(3)?).unwrap_or_else(now_utc),
        ref_id: row.get(4)?,
        details: json_value(&payload).unwrap_or(serde_json::Value::Null),
    })
}

trait OptionalRow<T> {
    fn optional(self) -> std::result::Result<Option<T>, rusqlite::Error>;
}

impl<T> OptionalRow<T> for std::result::Result<T, rusqlite::Error> {
    fn optional(self) -> std::result::Result<Option<T>, rusqlite::Error> {
        match self {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(error),
        }
    }
}
