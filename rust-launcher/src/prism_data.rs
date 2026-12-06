use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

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
    let candidates = [root.join("elyprismlauncher.cfg"), root.join("prismlauncher.cfg")];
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
        eprintln!("unknown accounts.json formatVersion: {}", file.format_version);
    }

    Ok(file.accounts)
}

fn read_instances(root: &Path, settings: &BTreeMap<String, String>) -> Result<Vec<Instance>> {
    let mut dirs = Vec::new();

    let primary = settings
        .get("InstanceDir")
        .map(String::as_str)
        .unwrap_or("instances");
    dirs.push(resolve_path(root, primary));

    if let Some(additional) = settings.get("AdditionalInstanceDirs") {
        if let Ok(paths) = serde_json::from_str::<Vec<String>>(additional) {
            dirs.extend(paths.into_iter().map(|path| resolve_path(root, &path)));
        }
    }

    let mut instances = Vec::new();
    for dir in dirs {
        if !dir.is_dir() {
            continue;
        }

        for entry in fs::read_dir(&dir).with_context(|| format!("failed to read {}", dir.display()))? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            if let Some(instance) = read_instance(&path)? {
                instances.push(instance);
            }
        }
    }

    instances.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(instances)
}

fn read_instance(path: &Path) -> Result<Option<Instance>> {
    let cfg_path = path.join("instance.cfg");
    if !cfg_path.exists() {
        return Ok(None);
    }

    let cfg = read_key_value_file(&cfg_path)
        .with_context(|| format!("failed to read {}", cfg_path.display()))?;

    let name = cfg
        .get("name")
        .cloned()
        .unwrap_or_else(|| path.file_name().unwrap_or_default().to_string_lossy().to_string());

    let minecraft_version = cfg
        .get("IntendedVersion")
        .or_else(|| cfg.get("lastLaunchVersion"))
        .or_else(|| cfg.get("ManagedPackID"))
        .cloned();

    Ok(Some(Instance {
        name,
        group: cfg.get("group").cloned(),
        icon: cfg.get("iconKey").or_else(|| cfg.get("icon")).cloned(),
        minecraft_version,
        path: path.to_path_buf(),
    }))
}

fn read_key_value_file(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(path)?;
    let mut out = BTreeMap::new();

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') || line.starts_with('[') {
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
