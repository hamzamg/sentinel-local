use super::*;

#[test]
fn missing_file_is_unknown() {
    let info = verify_signature_cached(Path::new(r"C:\definitely-missing\sentinel-test.exe"));
    assert_eq!(info.status, SignatureStatus::Unknown);
    assert!(info.error.is_some());
}

#[test]
fn unsigned_temp_file_is_not_reported_valid() {
    let path = std::env::temp_dir().join(format!(
        "sentinel-unsigned-{}-{}.txt",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or_default()
    ));
    std::fs::write(&path, b"not a signed executable").expect("write temp file");

    let info = verify_signature(&path);
    let _ = std::fs::remove_file(&path);

    assert_ne!(info.status, SignatureStatus::Valid);
    assert!(info.error.is_some());
}

#[test]
fn signed_system_binary_reports_publisher() {
    let path = Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe");
    if !path.is_file() {
        return;
    }
    let info = verify_signature_cached(path);
    assert_eq!(info.status, SignatureStatus::Valid);
    let signer = info.signer.unwrap_or_default();
    assert!(
        signer.to_ascii_lowercase().contains("microsoft"),
        "unexpected signer: {signer}"
    );
}
