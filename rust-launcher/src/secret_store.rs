//! Access-token storage.
//!
//! Tokens are bearer credentials for a Minecraft account, so they are kept in
//! the platform keychain when one is reachable. Portable and headless installs
//! often have no keychain at all, so there is an owner-only file fallback.

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const SERVICE: &str = "ElyPrismLauncher Ely.by";
const FALLBACK_DIR: &str = "elyby-secrets";

/// Stores `token` and returns a human-readable description of where it went.
pub fn store_access_token(root: &Path, profile_id: &str, token: &str) -> Result<String> {
    let key = secret_key(profile_id);
    let keyring_result =
        keyring::Entry::new(SERVICE, &key).and_then(|entry| entry.set_password(token));

    match keyring_result {
        Ok(()) => Ok("system keychain".to_string()),
        Err(error) => {
            let path = fallback_path(root, &key);
            write_restricted(&path, token.as_bytes()).with_context(|| {
                format!(
                    "system keychain unavailable ({error}) and fallback {} failed",
                    path.display()
                )
            })?;
            Ok("owner-only file".to_string())
        }
    }
}

/// Loads a stored token. `legacy_token` migrates tokens written by older
/// builds that still kept them inside `elyby-accounts.json`.
pub fn load_access_token(
    root: &Path,
    profile_id: &str,
    legacy_token: Option<&str>,
) -> Result<String> {
    let key = secret_key(profile_id);

    if let Ok(entry) = keyring::Entry::new(SERVICE, &key)
        && let Ok(token) = entry.get_password()
        && !token.is_empty()
    {
        return Ok(token);
    }

    let path = fallback_path(root, &key);
    if path.exists() {
        let token = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        return Ok(token.trim().to_string());
    }

    if let Some(token) = legacy_token.filter(|token| !token.is_empty()) {
        store_access_token(root, profile_id, token)?;
        return Ok(token.to_string());
    }

    bail!("no stored Ely.by token for this account; sign in again")
}

/// The profile id is hashed so the keychain entry never exposes the account
/// UUID to other applications listing credentials.
fn secret_key(profile_id: &str) -> String {
    let digest = Sha256::digest(profile_id.as_bytes());
    format!("elyby-{}", hex_lower(&digest[..16]))
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn fallback_path(root: &Path, key: &str) -> PathBuf {
    root.join(FALLBACK_DIR).join(format!("{key}.token"))
}

#[cfg(unix)]
fn write_restricted(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::os::unix::fs::OpenOptionsExt;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(not(unix))]
fn write_restricted(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_key_is_stable_and_hides_the_profile_id() {
        let key = secret_key("0123456789abcdef");
        assert!(key.starts_with("elyby-"));
        assert!(!key.contains("0123456789abcdef"));
        assert_eq!(key, secret_key("0123456789abcdef"));
        assert_ne!(key, secret_key("fedcba9876543210"));
    }
}
