use std::fs::File;
use std::io::Read;
use std::path::Path;

use sentinel_core::{Result, SentinelError};
use sha2::{Digest, Sha256};

const MAX_HASH_BYTES: u64 = 256 * 1024 * 1024;

/// Compute SHA-256 on demand. Files above 256 MiB are refused to avoid
/// unbounded I/O from a monitoring action.
pub fn sha256_file(path: &Path) -> Result<String> {
    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(SentinelError::Validation(
            "hash target is not a regular file".into(),
        ));
    }
    if metadata.len() > MAX_HASH_BYTES {
        return Err(SentinelError::Validation(format!(
            "file is larger than the {} MiB hashing limit",
            MAX_HASH_BYTES / 1024 / 1024
        )));
    }
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_known_content() {
        let path = std::env::temp_dir().join("sentinel-hash-test.txt");
        std::fs::write(&path, b"sentinel").expect("write fixture");
        let hash = sha256_file(&path).expect("hash");
        assert_eq!(hash.len(), 64);
        assert!(hash.chars().all(|ch| ch.is_ascii_hexdigit()));
        let _ = std::fs::remove_file(path);
    }
}
