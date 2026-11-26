//! Built-in detection rules shipped with the application. At first run they are
//! copied into the user's application-data rules directory so they remain
//! reviewable and editable. Existing files are never overwritten.

use std::path::Path;

pub const DEFAULT_RULES: &[(&str, &str)] = &[
    (
        "SL-0001-user-writable-process.toml",
        include_str!("../../../../config/detection-rules/SL-0001-user-writable-process.toml"),
    ),
    (
        "SL-0002-persistence-user-writable.toml",
        include_str!("../../../../config/detection-rules/SL-0002-persistence-user-writable.toml"),
    ),
    (
        "SL-0003-startup-after-process.toml",
        include_str!("../../../../config/detection-rules/SL-0003-startup-after-process.toml"),
    ),
    (
        "SL-0004-scripting-commandline.toml",
        include_str!("../../../../config/detection-rules/SL-0004-scripting-commandline.toml"),
    ),
    (
        "SL-0005-repeated-external.toml",
        include_str!("../../../../config/detection-rules/SL-0005-repeated-external.toml"),
    ),
    (
        "SL-0006-startup-service-path.toml",
        include_str!("../../../../config/detection-rules/SL-0006-startup-service-path.toml"),
    ),
    (
        "SL-0007-sensitive-service.toml",
        include_str!("../../../../config/detection-rules/SL-0007-sensitive-service.toml"),
    ),
    (
        "SL-0008-security-service-change.toml",
        include_str!("../../../../config/detection-rules/SL-0008-security-service-change.toml"),
    ),
    (
        "SL-0009-failed-logon.toml",
        include_str!("../../../../config/detection-rules/SL-0009-failed-logon.toml"),
    ),
    (
        "SL-0010-log-cleared.toml",
        include_str!("../../../../config/detection-rules/SL-0010-log-cleared.toml"),
    ),
    (
        "SL-0011-unusual-driver.toml",
        include_str!("../../../../config/detection-rules/SL-0011-unusual-driver.toml"),
    ),
    (
        "SL-0012-correlated-chain.toml",
        include_str!("../../../../config/detection-rules/SL-0012-correlated-chain.toml"),
    ),
];

pub fn ensure_default_rules(directory: &Path) -> std::io::Result<usize> {
    std::fs::create_dir_all(directory)?;
    let mut written = 0;
    for (name, contents) in DEFAULT_RULES {
        let path = directory.join(name);
        if !path.exists() {
            std::fs::write(&path, contents)?;
            written += 1;
        }
    }
    Ok(written)
}
