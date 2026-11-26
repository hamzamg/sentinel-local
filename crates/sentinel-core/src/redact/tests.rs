use super::*;

#[test]
fn redacts_password_equals() {
    let value = r#"powershell.exe -NoProfile -Password hunter2 -Command whoami"#;
    let redacted = redact_text(value);
    assert!(!redacted.contains("hunter2"));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn redacts_quoted_json_secret() {
    let value = r#"curl -d "{\"password\":\"s3cret value\"}" https://example.test"#;
    let redacted = redact_text(value);
    assert!(!redacted.contains("s3cret value"));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn redacts_bearer_and_authorization() {
    let value = "curl -H \"Authorization: Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.signaturetoken\" https://example.test";
    let redacted = redact_text(value);
    assert!(!redacted.contains("eyJhbGciOiJIUzI1NiJ9"));
    assert!(!redacted.contains("signaturetoken"));
    assert!(redacted.contains("[REDACTED]"));
}

#[test]
fn redacts_url_credentials() {
    let redacted = redact_text("https://user:supersecret@example.test/path");
    assert!(!redacted.contains("supersecret"));
    assert!(redacted.contains("[REDACTED]@"));
}

#[test]
fn redacts_known_token_prefixes() {
    let value = "ghp_1234567890abcdefghijklmnopqrstuvwxyz";
    assert!(!redact_text(value).contains("ghp_1234567890"));
    let aws = "AKIAIOSFODNN7EXAMPLE";
    assert!(!redact_text(aws).contains("IOSFODNN7EXAMPLE"));
}

#[test]
fn leaves_ordinary_text_alone() {
    let value = r#"C:\Program Files\App\app.exe --open document.txt"#;
    assert_eq!(redact_text(value), value);
}

#[test]
fn truncates_long_values() {
    let value = "a".repeat(5000);
    let redacted = redact_text(&value);
    assert!(redacted.chars().count() <= 4_097);
}
