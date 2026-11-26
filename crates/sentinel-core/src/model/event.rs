use super::*;

/// A normalized telemetry record. Event log records and snapshot-derived facts
/// share the same shape so rules, timeline and correlation use one contract.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventRecord {
    pub event_key: String,
    pub timestamp: DateTime<Utc>,
    pub channel: String,
    pub provider: String,
    pub event_id: u32,
    pub level: String,
    pub kind: String,
    pub summary: String,
    pub source: String,
    pub entity_key: Option<String>,
    pub process_id: Option<u32>,
    pub process_guid: Option<String>,
    pub image_path: Option<String>,
    pub user: Option<String>,
    pub remote_address: Option<String>,
    pub remote_port: Option<u16>,
    pub account: Option<String>,
    /// Redacted key/value details. Never contains raw command lines or secret values.
    pub fields: BTreeMap<String, String>,
    pub confidence_note: Option<String>,
}

impl EventRecord {
    pub fn new(kind: &str, source: &str, summary: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            event_key: crate::util::stable_key(&[
                kind,
                source,
                &now.timestamp_nanos_opt().unwrap_or_default().to_string(),
            ]),
            timestamp: now,
            channel: source.to_string(),
            provider: source.to_string(),
            event_id: 0,
            level: "information".to_string(),
            kind: kind.to_string(),
            summary: summary.into(),
            source: source.to_string(),
            entity_key: None,
            process_id: None,
            process_guid: None,
            image_path: None,
            user: None,
            remote_address: None,
            remote_port: None,
            account: None,
            fields: BTreeMap::new(),
            confidence_note: None,
        }
    }
}

/// A snapshot change or observation that can trigger a rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fact {
    pub kind: String,
    pub timestamp: DateTime<Utc>,
    pub entity_key: String,
    pub display_name: String,
    pub process_id: Option<u32>,
    pub process_guid: Option<String>,
    pub image_path: Option<String>,
    pub signature_status: SignatureStatus,
    pub user: Option<String>,
    pub path_scope: PathScope,
    pub command_line: Option<String>,
    pub remote_address: Option<String>,
    pub remote_port: Option<u16>,
    pub account: Option<String>,
    pub details: BTreeMap<String, String>,
    pub source: String,
    pub confidence_note: Option<String>,
}

impl Fact {
    pub fn new(kind: &str, entity_key: impl Into<String>, display_name: impl Into<String>) -> Self {
        Self {
            kind: kind.to_string(),
            timestamp: Utc::now(),
            entity_key: entity_key.into(),
            display_name: display_name.into(),
            process_id: None,
            process_guid: None,
            image_path: None,
            signature_status: SignatureStatus::Unknown,
            user: None,
            path_scope: PathScope::Other,
            command_line: None,
            remote_address: None,
            remote_port: None,
            account: None,
            details: BTreeMap::new(),
            source: "snapshot".to_string(),
            confidence_note: None,
        }
    }

    pub fn with_process(mut self, pid: u32, image_path: Option<String>) -> Self {
        self.process_id = Some(pid);
        if let Some(path) = image_path {
            self.path_scope = crate::paths::classify_path(&path);
            self.image_path = Some(path);
        }
        self
    }

    pub fn with_signature(mut self, status: SignatureStatus) -> Self {
        self.signature_status = status;
        self
    }

    pub fn with_user(mut self, user: Option<String>) -> Self {
        self.user = user;
        self
    }

    /// Convert a fact into a persisted event so timeline and correlation share
    /// the same indexed store.
    pub fn to_event(&self) -> EventRecord {
        let mut event = EventRecord::new(&self.kind, &self.source, &self.display_name);
        event.timestamp = self.timestamp;
        event.channel = format!("collector:{}", self.source);
        event.provider = self.source.clone();
        event.entity_key = Some(self.entity_key.clone());
        event.process_id = self.process_id;
        event.process_guid = self.process_guid.clone();
        event.image_path = self.image_path.clone();
        event.user = self.user.clone();
        event.remote_address = self.remote_address.clone();
        event.remote_port = self.remote_port;
        event.account = self.account.clone();
        event.fields = self.details.clone();
        event.confidence_note = self.confidence_note.clone();
        event
    }
}
