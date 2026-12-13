// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `MetadataHandler` from `launcher/minecraft/mod/MetadataHandler.h`.
//! Handles parsing mod metadata from JAR files (fabric.mod.json, mcmod.info, etc.).

use crate::resource::{ModMetadata, ModDependency, ModLicense};
use std::path::Path;
use zip::ZipArchive;
use std::fs::File;
use std::io::Read;

/// Metadata handler for mod files.
pub struct ModMetadataHandler;

impl ModMetadataHandler {
    /// Extract metadata from a mod JAR file.
    pub fn extract_metadata(jar_path: &Path) -> crate::Result<ModMetadata> {
        let file = File::open(jar_path)?;
        let mut archive = ZipArchive::new(file)?;

        // Try fabric.mod.json first (Fabric/Quilt)
        if let Ok(mut entry) = archive.by_name("fabric.mod.json") {
            let mut contents = String::new();
            entry.read_to_string(&mut contents)?;
            if let Ok(meta) = serde_json::from_str::<ModMetadata>(&contents) {
                return Ok(meta);
            }
        }

        // Try mcmod.info (Forge)
        if let Ok(mut entry) = archive.by_name("mcmod.info") {
            let mut contents = String::new();
            entry.read_to_string(&mut contents)?;
            if let Ok(meta) = Self::parse_mcmod_info(&contents) {
                return Ok(meta);
            }
        }

        // Try META-INF/mods.toml (NeoForge)
        if let Ok(mut entry) = archive.by_name("META-INF/mods.toml") {
            let mut contents = String::new();
            entry.read_to_string(&mut contents)?;
            if let Ok(meta) = Self::parse_mods_toml(&contents) {
                return Ok(meta);
            }
        }

        // Try META-INF/MANIFEST.MF for basic info
        if let Ok(mut entry) = archive.by_name("META-INF/MANIFEST.MF") {
            let mut contents = String::new();
            entry.read_to_string(&mut contents)?;
            if let Some(meta) = Self::parse_manifest(&contents) {
                return Ok(meta);
            }
        }

        Ok(ModMetadata::default())
    }

    fn parse_mcmod_info(contents: &str) -> Option<ModMetadata> {
        #[derive(serde::Deserialize)]
        struct McModInfo {
            modlist: Vec<McModEntry>,
        }

        #[derive(serde::Deserialize)]
        struct McModEntry {
            modid: String,
            name: String,
            version: String,
            description: Option<String>,
            url: Option<String>,
            authors: Option<Vec<String>>,
            credits: Option<String>,
            logoFile: Option<String>,
            dependencies: Option<Vec<String>>,
        }

        let parsed: McModInfo = serde_json::from_str(contents).ok()?;
        let entry = parsed.modlist.into_iter().next()?;

        let mut meta = ModMetadata::default();
        meta.mod_id = entry.modid;
        meta.name = entry.name;
        meta.version = entry.version;
        meta.description = entry.description.unwrap_or_default();
        meta.authors = entry.authors.unwrap_or_default();
        meta.homepage = entry.url.unwrap_or_default();
        meta.icon_file = entry.logoFile.unwrap_or_default();

        if let Some(deps) = entry.dependencies {
            meta.dependencies = deps.into_iter().map(|d| ModDependency {
                mod_id: d,
                version_range: String::new(),
                mandatory: true,
                side: "both".to_string(),
            }).collect();
        }

        Some(meta)
    }

    fn parse_mods_toml(contents: &str) -> Option<ModMetadata> {
        #[derive(serde::Deserialize)]
        struct ModsToml {
            mods: Vec<TomlModEntry>,
        }

        #[derive(serde::Deserialize)]
        struct TomlModEntry {
            mod_id: String,
            version: String,
            display_name: Option<String>,
            description: Option<String>,
            authors: Option<Vec<String>>,
            license: Option<String>,
            issue_tracker_url: Option<String>,
            logo_file: Option<String>,
            dependencies: Option<Vec<TomlDependency>>,
        }

        #[derive(serde::Deserialize)]
        struct TomlDependency {
            mod_id: String,
            mandatory: bool,
            version_range: String,
            ordering: Option<String>,
            side: Option<String>,
        }

        let parsed: ModsToml = toml::from_str(contents).ok()?;
        let entry = parsed.mods.into_iter().next()?;

        let mut meta = ModMetadata::default();
        meta.mod_id = entry.mod_id;
        meta.name = entry.display_name.unwrap_or_default();
        meta.version = entry.version;
        meta.description = entry.description.unwrap_or_default();
        meta.authors = entry.authors.unwrap_or_default();
        meta.issue_tracker = entry.issue_tracker_url.unwrap_or_default();
        meta.icon_file = entry.logo_file.unwrap_or_default();

        if let Some(license) = entry.license {
            meta.custom.insert("license".to_string(), serde_json::Value::String(license));
        }

        if let Some(deps) = entry.dependencies {
            meta.dependencies = deps.into_iter().map(|d| ModDependency {
                mod_id: d.mod_id,
                version_range: d.version_range,
                mandatory: d.mandatory,
                side: d.side.unwrap_or_else(|| "both".to_string()),
            }).collect();
        }

        Some(meta)
    }

    fn parse_manifest(contents: &str) -> Option<ModMetadata> {
        let mut meta = ModMetadata::default();
        for line in contents.lines() {
            if let Some((key, value)) = line.split_once(':') {
                let key = key.trim();
                let value = value.trim();
                match key {
                    "Implementation-Title" => meta.name = value.to_string(),
                    "Implementation-Version" => meta.version = value.to_string(),
                    "Implementation-URL" => meta.custom.insert("homepage".to_string(), serde_json::Value::String(value.to_string())),
                    "Built-By" => meta.authors = vec![value.to_string()],
                    _ => {}
                }
            }
        }
        if !meta.name.is_empty() || !meta.version.is_empty() {
            Some(meta)
        } else {
            None
        }
    }
}