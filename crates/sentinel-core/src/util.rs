use sha2::{Digest, Sha256};

/// Stable short key for entity/dedup identities. Not a cryptographic signature;
/// it is a deterministic local identifier.
pub fn stable_key(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part.as_bytes());
        hasher.update([0u8]);
    }
    let digest = hasher.finalize();
    hex::encode(&digest[..16])
}

pub fn process_identity(
    boot_id: &str,
    pid: u32,
    creation_time: Option<chrono::DateTime<chrono::Utc>>,
) -> String {
    match creation_time {
        Some(created) => stable_key(&[
            "process",
            boot_id,
            &pid.to_string(),
            &created.timestamp_millis().to_string(),
        ]),
        None => stable_key(&["process-unknown", boot_id, &pid.to_string()]),
    }
}

pub fn network_identity(
    boot_id: &str,
    pid: u32,
    protocol: &str,
    local_address: &str,
    local_port: u16,
    remote_address: Option<&str>,
    remote_port: Option<u16>,
) -> String {
    stable_key(&[
        "network",
        boot_id,
        &pid.to_string(),
        protocol,
        local_address,
        &local_port.to_string(),
        remote_address.unwrap_or(""),
        &remote_port.unwrap_or(0).to_string(),
    ])
}

pub fn entity_key_for_image(path: Option<&str>, fallback: &str) -> String {
    match path {
        Some(path) if !path.is_empty() => {
            format!("path:{}", crate::paths::normalize_path(path))
        }
        _ => fallback.to_string(),
    }
}

pub fn truncate_chars(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        let mut result: String = value.chars().take(max).collect();
        result.push('…');
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    #[test]
    fn stable_keys_are_deterministic_and_distinct() {
        assert_eq!(stable_key(&["a", "b"]), stable_key(&["a", "b"]));
        assert_ne!(stable_key(&["a", "b"]), stable_key(&["a", "c"]));
    }

    #[test]
    fn process_identity_changes_when_creation_time_changes() {
        let created = Utc.with_ymd_and_hms(2026, 11, 24, 10, 0, 0).unwrap();
        let one = process_identity("boot", 42, Some(created));
        let two = process_identity("boot", 42, Some(created + chrono::Duration::seconds(1)));
        assert_ne!(one, two);
    }
}
