#![forbid(unsafe_code)]

//! Baseline policy helpers.
//!
//! Storage owns baseline persistence. This crate owns the naming and approval
//! policy so the UI and backend share the same rules.

use sentinel_core::{Result, SentinelError};

pub const INITIAL_LABEL: &str = "Initial / Unreviewed";
pub const BASELINE_NEVER_TRUSTED_BY_DEFAULT: bool = true;

/// A baseline item key is stable across process restarts but specific enough to
/// avoid trusting an entire directory or wildcard.
pub fn baseline_key(item_type: &str, name: &str, path: Option<&str>) -> String {
    let path = path
        .map(sentinel_core::paths::normalize_path)
        .unwrap_or_default();
    let name = name.to_ascii_lowercase();
    format!("{item_type}:{}:{}", name, path)
}

pub fn validate_approval_reason(reason: &str) -> Result<()> {
    let reason = reason.trim();
    if reason.len() < 4 {
        return Err(SentinelError::Validation(
            "a specific approval reason is required".into(),
        ));
    }
    if reason.len() > 500 {
        return Err(SentinelError::Validation(
            "approval reason is too long".into(),
        ));
    }
    if reason.contains('*')
        || reason.eq_ignore_ascii_case("trust all")
        || reason.eq_ignore_ascii_case("approved")
    {
        return Err(SentinelError::Validation(
            "approval must describe why this specific item is expected".into(),
        ));
    }
    Ok(())
}

pub fn scope_description() -> &'static str {
    "Baselines record observed state. They are not a trust list until a user reviews and approves individual items with a reason."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_normalize_paths_and_names() {
        assert_eq!(
            baseline_key("service", "TestSvc", Some(r"C:\Program Files\App\svc.exe")),
            "service:testsvc:c:\\program files\\app\\svc.exe"
        );
    }

    #[test]
    fn rejects_broad_or_empty_reasons() {
        assert!(validate_approval_reason("").is_err());
        assert!(validate_approval_reason("ok").is_err());
        assert!(validate_approval_reason("trust all").is_err());
        assert!(validate_approval_reason("vendor updater installed 2026-11-20").is_ok());
    }
}
