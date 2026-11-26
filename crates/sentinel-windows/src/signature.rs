use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use sentinel_core::model::{SignatureInfo, SignatureStatus};
use sentinel_core::time::now_utc;
use serde::Deserialize;

mod trust;

use trust::TrustState;

const TRUST_E_NOSIGNATURE: i32 = 0x800B0100u32 as i32;
const CERT_E_EXPIRED: i32 = 0x800B0101u32 as i32;
const CERT_E_UNTRUSTEDROOT: i32 = 0x800B0109u32 as i32;
const CERT_E_CHAINING: i32 = 0x800B010Au32 as i32;
const CERT_E_REVOKED: i32 = 0x800B010Cu32 as i32;
const CERT_E_WRONG_USAGE: i32 = 0x800B0110u32 as i32;
const TRUST_E_EXPLICIT_DISTRUST: i32 = 0x800B0111u32 as i32;
const TRUST_E_BAD_DIGEST: i32 = 0x80096010u32 as i32;
const CRYPT_E_SECURITY_SETTINGS: i32 = 0x80092026u32 as i32;
const TRUST_E_PROVIDER_UNKNOWN: i32 = 0x800B0001u32 as i32;
const TRUST_E_SUBJECT_FORM_UNKNOWN: i32 = 0x800B0003u32 as i32;

/// Verify an Authenticode signature without UI and without network retrieval.
/// Returns `Unknown` with an error when the platform/provider cannot decide.
/// The publisher name is read from the signer certificate for valid
/// signatures; it is context, never proof of safe behavior.
pub fn verify_signature(path: &Path) -> SignatureInfo {
    let checked_at = Some(now_utc());
    if !path.is_file() {
        return SignatureInfo {
            status: SignatureStatus::Unknown,
            signer: None,
            checked_at,
            error: Some("file not found".to_string()),
        };
    }
    let trust = TrustState::verify(path);
    let status = trust.status();
    let signer = trust.publisher();

    if status == 0 {
        return SignatureInfo {
            status: SignatureStatus::Valid,
            signer,
            checked_at,
            error: None,
        };
    }
    let status_unsigned = status == TRUST_E_NOSIGNATURE;
    let status_invalid = matches!(
        status,
        CERT_E_EXPIRED
            | CERT_E_UNTRUSTEDROOT
            | CERT_E_CHAINING
            | CERT_E_REVOKED
            | CERT_E_WRONG_USAGE
            | TRUST_E_EXPLICIT_DISTRUST
            | TRUST_E_BAD_DIGEST
            | CRYPT_E_SECURITY_SETTINGS
    );
    let status_unknown = matches!(
        status,
        TRUST_E_PROVIDER_UNKNOWN | TRUST_E_SUBJECT_FORM_UNKNOWN
    );
    let signature_status = if status_unsigned {
        SignatureStatus::Unsigned
    } else if status_invalid {
        SignatureStatus::Invalid
    } else if status_unknown {
        SignatureStatus::Unknown
    } else {
        // Any other provider error is unknown, never silently "valid".
        SignatureStatus::Unknown
    };
    SignatureInfo {
        status: signature_status,
        signer: None,
        checked_at,
        error: Some(format!("WinVerifyTrust 0x{:08X}", status as u32)),
    }
}

struct CachedSignature {
    signature: SignatureInfo,
    modified: Option<SystemTime>,
    checked: Instant,
}

const SIGNATURE_CACHE_TTL: Duration = Duration::from_secs(3_600);
const SIGNATURE_CACHE_LIMIT: usize = 4_096;

static SIGNATURE_CACHE: OnceLock<Mutex<HashMap<PathBuf, CachedSignature>>> = OnceLock::new();

#[derive(Debug, Deserialize)]
struct SignatureDto {
    path: String,
    status: String,
    signer: Option<String>,
    message: Option<String>,
}

fn cache_get(path: &Path) -> Option<SignatureInfo> {
    let modified = std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok();
    let cache = SIGNATURE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let guard = cache.lock().ok()?;
    let entry = guard.get(path)?;
    if entry.modified == modified && entry.checked.elapsed() < SIGNATURE_CACHE_TTL {
        Some(entry.signature.clone())
    } else {
        None
    }
}

fn cache_put(path: &Path, signature: SignatureInfo) {
    let modified = std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok();
    let cache = SIGNATURE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = cache.lock() {
        if guard.len() >= SIGNATURE_CACHE_LIMIT {
            guard.clear();
        }
        guard.insert(
            path.to_path_buf(),
            CachedSignature {
                signature,
                modified,
                checked: Instant::now(),
            },
        );
    }
}

/// Verify one Authenticode signature with the bounded cache.
pub fn verify_signature_cached(path: &Path) -> SignatureInfo {
    let path = path.to_path_buf();
    verify_signatures_cached(std::slice::from_ref(&path))
        .remove(&path)
        .unwrap_or_else(|| SignatureInfo::unknown("signature result was unavailable"))
}

/// Verify a batch with one-hour caching. Embedded signatures are checked with
/// WinVerifyTrust; files without an embedded signature are then checked through
/// a single fixed PowerShell call so catalog-signed Windows binaries are not
/// mislabeled as unsigned.
pub fn verify_signatures_cached(paths: &[PathBuf]) -> HashMap<PathBuf, SignatureInfo> {
    let mut result = HashMap::new();
    let mut pending = Vec::new();
    let mut fallback_unsigned = HashMap::new();
    for path in paths {
        if let Some(signature) = cache_get(path) {
            result.insert(path.clone(), signature);
            continue;
        }
        let signature = verify_signature(path);
        if signature.status == SignatureStatus::Unsigned {
            fallback_unsigned.insert(path.clone(), signature.clone());
            pending.push(path.clone());
        } else {
            cache_put(path, signature.clone());
            result.insert(path.clone(), signature);
        }
    }

    if !pending.is_empty() {
        match verify_catalog_signatures(&pending) {
            Ok(checked) => {
                for path in &pending {
                    let signature = checked
                        .get(path)
                        .cloned()
                        .or_else(|| fallback_unsigned.get(path).cloned())
                        .unwrap_or_else(|| {
                            SignatureInfo::unknown("catalog signature check returned no result")
                        });
                    cache_put(path, signature.clone());
                    result.insert(path.clone(), signature);
                }
            }
            Err(error) => {
                for path in &pending {
                    let signature = SignatureInfo {
                        status: SignatureStatus::Unknown,
                        signer: None,
                        checked_at: Some(now_utc()),
                        error: Some(format!("catalog signature check failed: {error}")),
                    };
                    cache_put(path, signature.clone());
                    result.insert(path.clone(), signature);
                }
            }
        }
    }

    for path in paths {
        result
            .entry(path.clone())
            .or_insert_with(|| SignatureInfo::unknown("signature was not checked"));
    }
    result
}

fn verify_catalog_signatures(paths: &[PathBuf]) -> Result<HashMap<PathBuf, SignatureInfo>, String> {
    let encoded_paths = serde_json::to_string(paths).map_err(|error| error.to_string())?;
    let temp_path = std::env::temp_dir().join(format!(
        "sentinel-signatures-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or_default()
    ));
    std::fs::write(&temp_path, encoded_paths).map_err(|error| error.to_string())?;
    let escaped = temp_path.to_string_lossy().replace('\'', "''");
    let script = format!(
        r#"
Import-Module Microsoft.PowerShell.Security -ErrorAction Stop
$pathList = Get-Content -LiteralPath '{escaped}' -Raw | ConvertFrom-Json
$items = @(foreach ($itemPath in $pathList) {{
  $signature = $null
  $message = $null
  try {{
    $signature = Get-AuthenticodeSignature -LiteralPath $itemPath -ErrorAction Stop
  }} catch {{
    $message = $_.Exception.Message
  }}
  $signer = $null
  if ($signature -and $signature.SignerCertificate) {{
    $signer = $signature.SignerCertificate.GetNameInfo(
      [System.Security.Cryptography.X509Certificates.X509NameType]::SimpleName, $false)
  }}
  [pscustomobject]@{{
    path = $itemPath
    status = if ($signature) {{ $signature.Status.ToString() }} else {{ 'UnknownError' }}
    signer = $signer
    message = if ($message) {{ $message }} elseif ($signature) {{ $signature.StatusMessage }} else {{ $null }}
  }}
}})
ConvertTo-Json -InputObject $items -Depth 4 -Compress
"#
    );
    let raw = crate::adapters::run_powershell(&script).map_err(|error| error.to_string());
    let _ = std::fs::remove_file(&temp_path);
    let raw = raw?;
    let value: serde_json::Value = serde_json::from_str(raw.trim_start_matches('\u{feff}'))
        .map_err(|error| format!("signature JSON: {error}"))?;
    let items = match value {
        serde_json::Value::Array(items) => items,
        serde_json::Value::Null => Vec::new(),
        other => vec![other],
    };
    let mut result = HashMap::new();
    for item in items {
        let dto: SignatureDto =
            serde_json::from_value(item).map_err(|error| format!("signature item: {error}"))?;
        let path = PathBuf::from(&dto.path);
        let status = match dto.status.as_str() {
            "Valid" => SignatureStatus::Valid,
            "NotSigned" => SignatureStatus::Unsigned,
            "HashMismatch" | "NotTrusted" => SignatureStatus::Invalid,
            _ => SignatureStatus::Unknown,
        };
        result.insert(
            path,
            SignatureInfo {
                status,
                signer: dto.signer,
                checked_at: Some(now_utc()),
                error: if status == SignatureStatus::Valid {
                    None
                } else {
                    dto.message
                },
            },
        );
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
