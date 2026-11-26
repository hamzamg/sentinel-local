use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use sentinel_core::model::{SignatureInfo, SignatureStatus, StartupEntry};
use sentinel_core::redact::redact_text;
use sentinel_core::time::now_utc;
use sentinel_core::util::stable_key;
use sentinel_core::{Result, SentinelError};
use serde::Deserialize;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::types::FromRegValue;

use crate::adapters::{parse_command_line, run_powershell};
use crate::verify_signatures_cached;

const RUN_KEYS: &[(&str, &str, &str)] = &[
    (
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        "registry_run",
        "HKCU Run",
    ),
    (
        r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
        "registry_run_once",
        "HKCU RunOnce",
    ),
];

const MACHINE_RUN_KEYS: &[(&str, &str, &str)] = &[
    (
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        "registry_run",
        "HKLM Run",
    ),
    (
        r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
        "registry_run_once",
        "HKLM RunOnce",
    ),
    (
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
        "registry_run",
        "HKLM Run (32-bit view)",
    ),
    (
        r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\RunOnce",
        "registry_run_once",
        "HKLM RunOnce (32-bit view)",
    ),
];

/// Collect Run/RunOnce values and startup-folder entries. Registry reads are
/// read-only. Shortcut targets are resolved through a fixed WScript.Shell call;
/// if that fails, the `.lnk` itself remains recorded.
pub fn collect_startup() -> Result<Vec<StartupEntry>> {
    let now = now_utc();
    let mut entries = BTreeMap::new();

    for (path, source, label) in RUN_KEYS {
        collect_run_key(
            RegKey::predef(HKEY_CURRENT_USER),
            path,
            source,
            label,
            now,
            &mut entries,
        );
    }
    for (path, source, label) in MACHINE_RUN_KEYS {
        collect_run_key(
            RegKey::predef(HKEY_LOCAL_MACHINE),
            path,
            source,
            label,
            now,
            &mut entries,
        );
    }

    for (folder, source) in startup_folders() {
        let Ok(read_dir) = std::fs::read_dir(&folder) else {
            continue;
        };
        for file in read_dir.flatten() {
            let path = file.path();
            if !path.is_file()
                || path
                    .file_name()
                    .is_some_and(|name| name.eq_ignore_ascii_case("desktop.ini"))
            {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or("startup item")
                .to_string();
            let location = folder.to_string_lossy().to_string();
            let key = stable_key(&["startup", source, &location, &name]);
            entries.insert(
                key.clone(),
                StartupEntry {
                    entry_key: key,
                    name,
                    location,
                    source: source.to_string(),
                    target_path: Some(path.to_string_lossy().to_string()),
                    command_line: None,
                    signature: SignatureInfo {
                        status: SignatureStatus::Unknown,
                        signer: None,
                        checked_at: None,
                        error: Some("startup shortcut target not resolved".into()),
                    },
                    first_seen: now,
                    last_seen: now,
                    is_new: false,
                },
            );
        }
    }

    let shortcuts = entries
        .values()
        .filter_map(|entry| entry.target_path.as_deref())
        .map(PathBuf::from)
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
        })
        .collect::<Vec<_>>();
    if !shortcuts.is_empty() {
        let resolved = resolve_shortcut_targets(&shortcuts);
        for entry in entries.values_mut() {
            let Some(path) = entry.target_path.as_deref().map(PathBuf::from) else {
                continue;
            };
            if path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
                && let Some(target) = resolved.get(&path)
            {
                entry.target_path = Some(target.clone());
            }
        }
    }

    let paths = entries
        .values()
        .filter_map(|entry| entry.target_path.as_deref())
        .map(PathBuf::from)
        .filter(|path| {
            !path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
        })
        .collect::<Vec<_>>();
    let signatures = verify_signatures_cached(&paths);
    for entry in entries.values_mut() {
        entry.signature = match entry.target_path.as_deref().map(PathBuf::from) {
            Some(path)
                if path
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk")) =>
            {
                SignatureInfo::unknown("startup shortcut target not resolved")
            }
            Some(path) => signatures.get(&path).cloned().unwrap_or_else(|| {
                SignatureInfo::unknown("startup target is unavailable or not a file")
            }),
            None => SignatureInfo::unknown("startup target is unavailable"),
        };
    }

    Ok(entries.into_values().collect())
}

fn collect_run_key(
    hive: RegKey,
    path: &str,
    source: &str,
    label: &str,
    now: chrono::DateTime<chrono::Utc>,
    entries: &mut BTreeMap<String, StartupEntry>,
) {
    let Ok(key) = hive.open_subkey_with_flags(path, KEY_READ) else {
        return;
    };
    for (name, value) in key.enum_values().flatten() {
        let Ok(command) = String::from_reg_value(&value) else {
            continue;
        };
        if command.trim().is_empty() {
            continue;
        }
        let (target_path, redacted) = parse_command_line(Some(&command));
        let key = stable_key(&["startup", source, label, &name]);
        entries.insert(
            key.clone(),
            StartupEntry {
                entry_key: key,
                name,
                location: label.to_string(),
                source: source.to_string(),
                target_path,
                command_line: redacted.map(|value| redact_text(&value)),
                signature: SignatureInfo::unknown("signature pending batch check"),
                first_seen: now,
                last_seen: now,
                is_new: false,
            },
        );
    }
}

fn startup_folders() -> Vec<(PathBuf, &'static str)> {
    let mut folders = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        folders.push((
            Path::new(&appdata).join(r"Microsoft\Windows\Start Menu\Programs\Startup"),
            "startup_folder_user",
        ));
    }
    if let Ok(program_data) = std::env::var("PROGRAMDATA") {
        folders.push((
            Path::new(&program_data).join(r"Microsoft\Windows\Start Menu\Programs\Startup"),
            "startup_folder_machine",
        ));
    }
    folders
}

#[derive(Debug, Deserialize)]
struct ShortcutDto {
    path: String,
    target: Option<String>,
}

/// Resolve `.lnk` targets with the fixed, read-only WScript.Shell COM API.
/// A failure leaves the shortcut recorded as a file rather than dropping it.
fn resolve_shortcut_targets(paths: &[PathBuf]) -> HashMap<PathBuf, String> {
    let Ok(encoded_paths) = serde_json::to_string(paths) else {
        return HashMap::new();
    };
    let temp_path = std::env::temp_dir().join(format!(
        "sentinel-shortcuts-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or_default()
    ));
    if std::fs::write(&temp_path, encoded_paths).is_err() {
        return HashMap::new();
    }
    let escaped = temp_path.to_string_lossy().replace('\'', "''");
    let script = format!(
        r#"
$shell = New-Object -ComObject WScript.Shell
$pathList = Get-Content -LiteralPath '{escaped}' -Raw | ConvertFrom-Json
$items = @(foreach ($itemPath in $pathList) {{
  $target = $null
  try {{
    $shortcut = $shell.CreateShortcut($itemPath)
    if ($shortcut.TargetPath) {{ $target = $shortcut.TargetPath }}
  }} catch {{
    $target = $null
  }}
  [pscustomobject]@{{ path = $itemPath; target = $target }}
}})
ConvertTo-Json -InputObject $items -Depth 3 -Compress
"#
    );
    let raw = run_powershell(&script);
    let _ = std::fs::remove_file(&temp_path);
    let Ok(raw) = raw else {
        return HashMap::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw.trim_start_matches('\u{feff}'))
    else {
        return HashMap::new();
    };
    let items = match value {
        serde_json::Value::Array(items) => items,
        serde_json::Value::Null => Vec::new(),
        other => vec![other],
    };
    let mut result = HashMap::new();
    for item in items {
        let Ok(dto) = serde_json::from_value::<ShortcutDto>(item) else {
            continue;
        };
        if let Some(target) = dto.target.filter(|value| !value.trim().is_empty()) {
            result.insert(PathBuf::from(dto.path), target);
        }
    }
    result
}

pub fn startup_scan_error() -> Option<SentinelError> {
    None
}
