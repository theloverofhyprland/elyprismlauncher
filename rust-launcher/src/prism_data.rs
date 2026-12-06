//! Read-only loading of existing PrismLauncher data.
//!
//! Several parsed fields (launcher settings, full account records) are not read
//! by the prototype UI yet but are part of the data model the later editor and
//! launch stages will consume, so dead-code is allowed deliberately here.
#![allow(dead_code)]

use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// uid of the Minecraft component inside `mmc-pack.json`.
const MINECRAFT_UID: &str = "net.minecraft";

#[derive(Debug, Clone)]
pub struct LauncherState {
    pub settings: BTreeMap<String, String>,
    pub accounts: Vec<Account>,
    pub instances: Vec<Instance>,
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub name: String,
    pub group: Option<String>,
    pub icon: Option<String>,
    pub minecraft_version: Option<String>,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Account {
    #[serde(default)]
    pub active: bool,
    #[serde(default, rename = "type")]
    pub account_type: String,
    #[serde(default)]
    pub profile: Option<AccountProfile>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AccountProfile {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Deserialize)]
struct AccountListFile {
    #[serde(default, rename = "formatVersion")]
    format_version: u32,
    #[serde(default)]
    accounts: Vec<Account>,
}

#[derive(Debug, Deserialize)]
struct PackFile {
    #[serde(default)]
    components: Vec<PackComponent>,
}

#[derive(Debug, Deserialize)]
struct PackComponent {
    #[serde(default)]
    uid: String,
    #[serde(default)]
    version: Option<String>,
}

pub fn load_fast(root: &Path) -> Result<LauncherState> {
    let settings = read_launcher_settings(root)?;
    let accounts = read_accounts(root)?;
    let instances = read_instances(root, &settings)?;

    Ok(LauncherState {
        settings,
        accounts,
        instances,
    })
}

fn read_launcher_settings(root: &Path) -> Result<BTreeMap<String, String>> {
    let candidates = [
        root.join("elyprismlauncher.cfg"),
        root.join("prismlauncher.cfg"),
    ];
    let Some(path) = candidates.iter().find(|path| path.exists()) else {
        return Ok(BTreeMap::new());
    };

    read_key_value_file(path).with_context(|| format!("failed to read {}", path.display()))
}

fn read_accounts(root: &Path) -> Result<Vec<Account>> {
    let path = root.join("accounts.json");
    if !path.exists() {
        return Ok(Vec::new());
    }

    let bytes = fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
    let file: AccountListFile = serde_json::from_slice(&bytes)
        .with_context(|| format!("failed to parse {}", path.display()))?;

    // Prism uses formatVersion 3 for Mojang/MSA account lists. Keep unknown versions readable,
    // but do not write them until the full account editor exists.
    if file.format_version != 0 && file.format_version != 3 {
        eprintln!(
            "unknown accounts.json formatVersion: {}",
            file.format_version
        );
    }

    Ok(file.accounts)
}

fn read_instances(root: &Path, settings: &BTreeMap<String, String>) -> Result<Vec<Instance>> {
    let mut dirs = Vec::new();
    let mut seen_dirs = HashSet::new();

    let primary = settings
        .get("InstanceDir")
        .map(String::as_str)
        .unwrap_or("instances");
    dirs.push(resolve_path(root, primary));

    if let Some(additional) = settings.get("AdditionalInstanceDirs") {
        dirs.extend(
            parse_additional_dirs(additional)
                .iter()
                .map(|path| resolve_path(root, path)),
        );
    }

    let mut instances = Vec::new();
    for dir in dirs {
        // The same folder can be listed both as InstanceDir and in
        // AdditionalInstanceDirs; scanning it twice would duplicate every instance.
        let key = fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone());
        if !seen_dirs.insert(key) || !dir.is_dir() {
            continue;
        }

        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                // A single unreadable instance folder must not stop the launcher
                // from showing all the other instances.
                eprintln!("skipping {}: {error}", dir.display());
                continue;
            }
        };

        for entry in entries {
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            match read_instance(&path) {
                Ok(Some(instance)) => instances.push(instance),
                Ok(None) => {}
                Err(error) => eprintln!("skipping {}: {error:#}", path.display()),
            }
        }
    }

    instances.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(instances)
}

/// `AdditionalInstanceDirs` is written by Prism as a JSON array, but older and
/// hand-edited configs use a plain separated list.
fn parse_additional_dirs(value: &str) -> Vec<String> {
    if let Ok(paths) = serde_json::from_str::<Vec<String>>(value) {
        return paths;
    }
    value
        .split(['\n', ';'])
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect()
}

fn read_instance(path: &Path) -> Result<Option<Instance>> {
    let cfg_path = path.join("instance.cfg");
    if !cfg_path.exists() {
        return Ok(None);
    }

    let cfg = read_key_value_file(&cfg_path)
        .with_context(|| format!("failed to read {}", cfg_path.display()))?;

    let name = cfg.get("name").cloned().unwrap_or_else(|| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    });

    // Modern Prism keeps the Minecraft version in mmc-pack.json; the cfg keys are
    // only present on instances migrated from older MultiMC/PolyMC layouts.
    let minecraft_version = read_pack_version(path).or_else(|| {
        cfg.get("IntendedVersion")
            .or_else(|| cfg.get("lastLaunchVersion"))
            .or_else(|| cfg.get("ManagedPackVersionName"))
            .cloned()
    });

    Ok(Some(Instance {
        name,
        group: cfg.get("group").cloned(),
        icon: cfg.get("iconKey").or_else(|| cfg.get("icon")).cloned(),
        minecraft_version,
        path: path.to_path_buf(),
    }))
}

fn read_pack_version(path: &Path) -> Option<String> {
    let bytes = fs::read(path.join("mmc-pack.json")).ok()?;
    let pack: PackFile = serde_json::from_slice(&bytes).ok()?;
    pack.components
        .into_iter()
        .find(|component| component.uid == MINECRAFT_UID)
        .and_then(|component| component.version)
}

pub(crate) fn read_key_value_file(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(path)?;
    let mut out = BTreeMap::new();

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty()
            || line.starts_with('#')
            || line.starts_with(';')
            || line.starts_with('[')
        {
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            out.insert(key.trim().to_string(), value.trim().to_string());
        }
    }

    Ok(out)
}

fn resolve_path(root: &Path, value: &str) -> PathBuf {
    let path = PathBuf::from(value);
    if path.is_absolute() {
        path
    } else {
        root.join(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_and_plain_additional_dirs() {
        assert_eq!(
            parse_additional_dirs(r#"["a","b"]"#),
            vec!["a".to_string(), "b".to_string()]
        );
        assert_eq!(
            parse_additional_dirs("a; b\nc"),
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
        assert!(parse_additional_dirs("").is_empty());
    }

    #[test]
    fn reads_minecraft_version_from_pack_file() {
        let dir = std::env::temp_dir().join(format!("elyprism-pack-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("mmc-pack.json"),
            br#"{"formatVersion":1,"components":[
                {"uid":"net.fabricmc.fabric-loader","version":"0.16.9"},
                {"uid":"net.minecraft","version":"1.21.4"}
            ]}"#,
        )
        .unwrap();
        assert_eq!(read_pack_version(&dir), Some("1.21.4".to_string()));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn key_value_parser_ignores_comments_and_sections() {
        let dir = std::env::temp_dir().join(format!("elyprism-cfg-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("instance.cfg");
        fs::write(
            path.as_path(),
            "[General]\n# note\nname = Test\nicon=default\n",
        )
        .unwrap();
        let cfg = read_key_value_file(&path).unwrap();
        assert_eq!(cfg.get("name").map(String::as_str), Some("Test"));
        assert_eq!(cfg.get("icon").map(String::as_str), Some("default"));
        assert_eq!(cfg.len(), 2);
        fs::remove_dir_all(dir).unwrap();
    }
}
