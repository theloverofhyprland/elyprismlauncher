use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const SERVICE: &str = "ElyPrismLauncher Ely.by";
const FALLBACK_DIR: &str = "elyby-secrets";

pub fn store_access_token(root: &Path, profile_id: &str, token: &str) -> Result<String> {
    let key = secret_key(profile_id);
    match keyring::Entry::new(SERVICE, &key).and_then(|entry| entry.set_password(token)) {
        Ok(()) => Ok(format!("keyring:{key}")),
        Err(error) => {
            let path = fallback_path(root, &key);
            write_restricted(&path, token.as_bytes()).with_context(|| {
                format!(
                    "failed to store token in system keychain ({error}) and fallback file {}",
                    path.display()
                )
            })?;
            Ok(format!("file:{}", path.display()))
        }
    }
}

pub fn load_access_token(root: &Path, profile_id: &str, legacy_token: Option<&str>) -> Result<String> {
    let key = secret_key(profile_id);
    if let Ok(entry) = keyring::Entry::new(SERVICE, &key)
        && let Ok(token) = entry.get_password()
        && !token.is_empty()
    {
        return Ok(token);
    }

    let path = fallback_path(root, &key);
    if path.exists() {
        return fs::read_to_string(&path)
            .map(|value| value.trim().to_string())
            .with_context(|| format!("failed to read fallback token {}", path.display()));
    }

    if let Some(token) = legacy_token
        && !token.is_empty()
    {
        store_access_token(root, profile_id, token)?;
        return Ok(token.to_string());
    }

    anyhow::bail!("Ely.by token for profile {profile_id} is missing from the system keychain")
}

fn secret_key(profile_id: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(profile_id.as_bytes());
    format!("elyby-{}", hex_lower(&hasher.finalize()[..16]))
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
    fn secret_key_is_stable_and_does_not_expose_profile_id() {
        let key = secret_key("0123456789abcdef");
        assert!(key.starts_with("elyby-"));
        assert!(!key.contains("0123456789abcdef"));
        assert_eq!(key, secret_key("0123456789abcdef"));
    }
}
