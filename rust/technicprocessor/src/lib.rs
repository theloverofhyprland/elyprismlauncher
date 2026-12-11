// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/technic/TechnicPackProcessor.cpp`.
//!
//! The instance/pack-profile machinery (`MinecraftInstance`,
//! `PackProfile`, `INISettingsObject` for `instance.cfg`) and the zip I/O
//! stay in C++; the port models the file layout as inputs and records the
//! `setComponentVersion`/`installJarMods`/`saveNow` calls in a
//! [`Hooks`] recorder, reproducing every decision and failure:
//!
//! - `bin/modpack.jar` present: its inner `version.json` (or the lack of a
//!   known Minecraft version) decides the path; `fmlversion.properties`
//!   supplies the MC version when the inner json lacks `inheritsFrom`;
//!   `forgeversion.properties` supplies the old-style 4-part forge version.
//! - otherwise a top-level `version.json`, or nothing but the given
//!   `minecraftVersion`.
//! - the libraries scan maps loader coordinates onto component uids,
//!   including the neoforge `--fml.neoForgeVersion`/`--fml.forgeVersion`
//!   game-argument scan and the old `1.7.10-` forge split quirk.

use ely_json::{require_document, require_object};
use serde_json::Value;

/// Approximates `INIFile::loadFile(QByteArray)` for the embedded
/// `*.properties` files (the Qt QSettings INI seam): line-based `key=value`
/// parsing, `#`/`;` comment lines skipped, values unescaped with the
/// `ely_inifile` rules.
pub fn parse_ini_bytes(data: &[u8]) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    let text = String::from_utf8_lossy(data);
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            out.insert(ely_inifile::unescape(key.trim()), ely_inifile::unescape(value.trim()));
        }
    }
    out
}

/// Fake of the readable zip surface (`ArchiveReader::goToFile`).
#[derive(Debug, Clone, Default)]
pub struct ZipContents {
    pub files: std::collections::BTreeMap<String, Vec<u8>>,
}

impl ZipContents {
    /// `ArchiveReader` accepts paths with or without a leading slash.
    fn norm(path: &str) -> &str {
        path.strip_prefix('/').unwrap_or(path)
    }
    pub fn has(&self, path: &str) -> bool {
        self.files.contains_key(Self::norm(path))
    }
    pub fn read(&self, path: &str) -> Option<&[u8]> {
        self.files.get(Self::norm(path)).map(Vec::as_slice)
    }
}

/// Inputs mirroring the on-disk layout checks.
#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub staging_path: String,
    pub minecraft_version: String,
    /// contents of `bin/modpack.jar` when that file exists
    pub modpack_jar: Option<ZipContents>,
    /// contents of the top-level `minecraft/bin/version.json` when present
    pub version_json: Option<Vec<u8>>,
}

/// Recorder standing in for PackProfile mutations.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hooks {
    pub component_versions: Vec<(String, String, bool)>,
    pub jar_mods_installed: Vec<String>,
    pub saved: u32,
}

impl Hooks {
    fn set_component_version(&mut self, uid: &str, version: &str, important: bool) {
        self.component_versions.push((uid.to_string(), version.to_string(), important));
    }
}

/// Mirrors `QString::section(sep, start)` / `section(sep, start, end)`:
/// fields joined back with the separator. `end == -1` means "to the end".
fn section(s: &str, sep: char, start: isize, end: isize) -> String {
    let fields: Vec<&str> = s.split(sep).collect();
    let start = if start < 0 { fields.len() as isize + start } else { start };
    let end = if end < 0 { fields.len() as isize + end + 1 } else { end + 1 };
    let start = start.max(0) as usize;
    let end = (end.max(0) as usize).min(fields.len());
    if start >= end {
        return String::new();
    }
    fields[start..end].join(&sep.to_string())
}

/// Mirrors `TechnicPackProcessor::run(...)` decision flow. `Ok(())` is the
/// `emit succeeded()` path; `Err(msg)` is `emit failed(msg)`.
pub fn run(hooks: &mut Hooks, inputs: &Inputs) -> Result<(), String> {
    let mut data: Vec<u8> = Vec::new();
    let mut fml_minecraft_version = String::new();

    if let Some(zip) = &inputs.modpack_jar {
        if zip.has("/version.json") {
            if zip.has("/fmlversion.properties") {
                let Some(fml) = zip.read("/fmlversion.properties") else {
                    return Err("Unable to open \"fmlversion.properties\"!".into());
                };
                let ini = parse_ini_bytes(fml);
                // iniFile["fmlbuild.mcversion"].toString() — missing -> ""
                fml_minecraft_version = ini
                    .get("fmlbuild.mcversion")
                    .cloned()
                    .unwrap_or_default();
            }
            let Some(vj) = zip.read("/version.json") else {
                return Err("Unable to open \"version.json\"!".into());
            };
            data = vj.to_vec();
        } else {
            if inputs.minecraft_version.is_empty() {
                return Err("Could not find \"version.json\" inside \"bin/modpack.jar\", but Minecraft version is unknown".into());
            }
            hooks.set_component_version("net.minecraft", &inputs.minecraft_version, true);
            hooks.jar_mods_installed.push("bin/modpack.jar".into());
            if zip.has("/forgeversion.properties") {
                let Some(forge) = zip.read("/forgeversion.properties") else {
                    return Err("Unable to open \"forgeversion.properties\"".into());
                };
                let ini = parse_ini_bytes(forge);
                let get = |k: &str| ini.get(k).cloned().unwrap_or_default();
                let major = get("forge.major.number");
                let minor = get("forge.minor.number");
                let revision = get("forge.revision.number");
                let build = get("forge.build.number");
                if major.is_empty() || minor.is_empty() || revision.is_empty() || build.is_empty() {
                    return Err("Invalid \"forgeversion.properties\"!".into());
                }
                hooks.set_component_version(
                    "net.minecraftforge",
                    &format!("{major}.{minor}.{revision}.{build}"),
                    false,
                );
            }
            hooks.saved += 1;
            return Ok(());
        }
    } else if let Some(vj) = &inputs.version_json {
        data = vj.clone();
    } else {
        hooks.set_component_version("net.minecraft", &inputs.minecraft_version, true);
        hooks.saved += 1;
        return Ok(());
    }

    // try { ... } catch (JSONValidationError)
    let doc = require_document(&data, "version.json")
        .map_err(|e| format!("Could not understand \"version.json\":\n{}", e.0))?;
    let root = require_object(&doc, "version.json")
        .map_err(|e| format!("Could not understand \"version.json\":\n{}", e.0))?;

    let mut pack_minecraft_version = ely_json::get_str(root, "inheritsFrom").to_string();
    if pack_minecraft_version.is_empty() {
        if fml_minecraft_version.is_empty() {
            return Err("Could not understand \"version.json\":\ninheritsFrom is missing".into());
        }
        pack_minecraft_version = fml_minecraft_version;
    }
    hooks.set_component_version("net.minecraft", &pack_minecraft_version, true);

    // root["libraries"].toArray() — missing -> empty
    if let Some(libraries) = ely_json::get_value(root, "libraries").as_array() {
        for library in libraries {
            let Some(library_object) = library.as_object() else { continue };
            let library_name = ely_json::get_str(library_object, "name");
            if library_name.starts_with("net.neoforged.fancymodloader:") {
                // it is neoforge
                let arguments = ely_json::get_value(root, "arguments");
                let mut neoforge_version = String::new();
                let mut is_version_arg = false;
                if let Some(game) = arguments.get("game").and_then(Value::as_array) {
                    for arg in game {
                        let argument = arg.as_str().unwrap_or("");
                        if is_version_arg {
                            neoforge_version = argument.to_string();
                            break;
                        } else {
                            is_version_arg =
                                "--fml.neoForgeVersion" == argument || "--fml.forgeVersion" == argument;
                        }
                    }
                }
                if !neoforge_version.is_empty() {
                    hooks.set_component_version("net.neoforged", &neoforge_version, false);
                }
                break;
            } else if (library_name.starts_with("net.minecraftforge:forge:")
                || library_name.starts_with("net.minecraftforge:fmlloader:"))
                && library_name.contains('-')
            {
                let library_version = section(library_name, ':', 2, -1);
                if !library_version.starts_with("1.7.10-") {
                    // section('-', 1)
                    hooks.set_component_version(
                        "net.minecraftforge",
                        &section(library_name, '-', 1, -1),
                        false,
                    );
                } else {
                    // section('-', 1, 1)
                    hooks.set_component_version(
                        "net.minecraftforge",
                        &section(library_name, '-', 1, 1),
                        false,
                    );
                }
                break;
            } else {
                // static QMap — iterated in sorted key order
                let loader_map: [(&str, &str); 3] = [
                    ("net.minecraftforge:minecraftforge:", "net.minecraftforge"),
                    ("net.fabricmc:fabric-loader:", "net.fabricmc.fabric-loader"),
                    ("org.quiltmc:quilt-loader:", "org.quiltmc.quilt-loader"),
                ];
                let mut keys: [(&str, &str); 3] = loader_map;
                keys.sort_by_key(|(k, _)| *k);
                for (loader, uid) in keys {
                    if library_name.starts_with(loader) {
                        hooks.set_component_version(uid, &section(library_name, ':', 2, -1), false);
                        break;
                    }
                }
            }
        }
    }
    hooks.saved += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zip(entries: &[(&str, &str)]) -> ZipContents {
        ZipContents {
            files: entries
                .iter()
                .map(|(k, v)| (ZipContents::norm(k).to_string(), v.as_bytes().to_vec()))
                .collect(),
        }
    }

    #[test]
    fn neither_jar_nor_json_uses_given_version() {
        let mut hooks = Hooks::default();
        let inputs = Inputs { minecraft_version: "1.20.1".into(), ..Default::default() };
        run(&mut hooks, &inputs).unwrap();
        assert_eq!(
            hooks.component_versions,
            vec![("net.minecraft".into(), "1.20.1".into(), true)]
        );
        assert_eq!(hooks.saved, 1);
    }

    #[test]
    fn neither_and_unknown_version_fails_only_for_jar_path() {
        // no jar, no version.json: succeeds even with empty version
        let mut hooks = Hooks::default();
        run(&mut hooks, &Inputs::default()).unwrap();
        assert_eq!(hooks.component_versions[0].1, "");
    }

    #[test]
    fn modpack_jar_without_inner_version_json_needs_mc_version() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            minecraft_version: String::new(),
            modpack_jar: Some(zip(&[("bin/modpack.jar.marker", "")])),
            version_json: None,
        };
        let err = run(&mut hooks, &inputs).unwrap_err();
        assert!(err.contains("Could not find \"version.json\" inside \"bin/modpack.jar\""));
    }

    #[test]
    fn modpack_jar_with_forge_properties() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            minecraft_version: "1.7.10".into(),
            modpack_jar: Some(zip(&[
                ("forgeversion.properties", "forge.major.number=10\nforge.minor.number=13\nforge.revision.number=4\nforge.build.number=1614\n"),
            ])),
            version_json: None,
        };
        run(&mut hooks, &inputs).unwrap();
        assert_eq!(
            hooks.component_versions,
            vec![
                ("net.minecraft".into(), "1.7.10".into(), true),
                ("net.minecraftforge".into(), "10.13.4.1614".into(), false),
            ]
        );
        assert_eq!(hooks.jar_mods_installed, vec!["bin/modpack.jar".to_string()]);
    }

    #[test]
    fn invalid_forge_properties_fails() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            minecraft_version: "1.7.10".into(),
            modpack_jar: Some(zip(&[
                ("forgeversion.properties", "forge.major.number=10\n"),
            ])),
            version_json: None,
        };
        assert_eq!(run(&mut hooks, &inputs).unwrap_err(), "Invalid \"forgeversion.properties\"!");
    }

    #[test]
    fn inner_version_json_without_inherits_from_uses_fml() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            minecraft_version: String::new(),
            modpack_jar: Some(zip(&[
                ("/version.json", r#"{"libraries": []}"#),
                ("/fmlversion.properties", "fmlbuild.mcversion=1.7.10\n"),
            ])),
            version_json: None,
        };
        run(&mut hooks, &inputs).unwrap();
        assert_eq!(
            hooks.component_versions,
            vec![("net.minecraft".into(), "1.7.10".into(), true)]
        );
    }

    #[test]
    fn inner_json_without_inherits_or_fml_fails() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            minecraft_version: "1.7.10".into(),
            modpack_jar: Some(zip(&[("/version.json", r#"{"libraries": []}"#)])),
            version_json: None,
        };
        let err = run(&mut hooks, &inputs).unwrap_err();
        assert_eq!(err, "Could not understand \"version.json\":\ninheritsFrom is missing");
    }

    #[test]
    fn broken_json_fails_with_cause() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            modpack_jar: Some(zip(&[("/version.json", "not json")])),
            ..Default::default()
        };
        let err = run(&mut hooks, &inputs).unwrap_err();
        assert!(err.starts_with("Could not understand \"version.json\":\n"));
    }

    #[test]
    fn forge_library_versions() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            version_json: Some(
                r#"{"inheritsFrom": "1.12.2", "libraries": [{"name": "net.minecraftforge:forge:1.12.2-14.23.5.2859"}]}"#.as_bytes().to_vec(),
            ),
            ..Default::default()
        };
        run(&mut hooks, &inputs).unwrap();
        assert_eq!(hooks.component_versions[1], ("net.minecraftforge".into(), "14.23.5.2859".into(), false));
    }

    #[test]
    fn old_forge_1_7_10_split() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            version_json: Some(
                r#"{"inheritsFrom": "1.7.10", "libraries": [{"name": "net.minecraftforge:forge:1.7.10-10.13.4.1614-1.7.10"}]}"#.as_bytes().to_vec(),
            ),
            ..Default::default()
        };
        run(&mut hooks, &inputs).unwrap();
        // section('-', 1, 1) keeps only the first dash field
        assert_eq!(hooks.component_versions[1].1, "10.13.4.1614");
    }

    #[test]
    fn neoforge_via_game_arguments() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            version_json: Some(
                r#"{"inheritsFrom": "1.20.1", "libraries": [{"name": "net.neoforged.fancymodloader:loader:2.0.7"}],
                    "arguments": {"game": ["--fml.neoForgeVersion", "20.1.76"]}}"#.as_bytes().to_vec(),
            ),
            ..Default::default()
        };
        run(&mut hooks, &inputs).unwrap();
        assert_eq!(hooks.component_versions[1], ("net.neoforged".into(), "20.1.76".into(), false));
    }

    #[test]
    fn neoforge_without_version_argument_skips() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            version_json: Some(
                r#"{"inheritsFrom": "1.20.1", "libraries": [{"name": "net.neoforged.fancymodloader:loader:2.0.7"}]}"#.as_bytes().to_vec(),
            ),
            ..Default::default()
        };
        run(&mut hooks, &inputs).unwrap();
        assert_eq!(hooks.component_versions.len(), 1); // only net.minecraft
    }

    #[test]
    fn fabric_and_quilt_loader_map() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            version_json: Some(
                r#"{"inheritsFrom": "1.20.1", "libraries": [
                     {"name": "net.fabricmc:fabric-loader:0.15.11"},
                     {"name": "org.quiltmc:quilt-loader:0.24.0"}]}"#.as_bytes().to_vec(),
            ),
            ..Default::default()
        };
        run(&mut hooks, &inputs).unwrap();
        // first match breaks the loop (fabric)
        assert_eq!(hooks.component_versions[1], ("net.fabricmc.fabric-loader".into(), "0.15.11".into(), false));
    }

    #[test]
    fn non_object_libraries_skipped() {
        let mut hooks = Hooks::default();
        let inputs = Inputs {
            staging_path: String::new(),
            version_json: Some(r#"{"inheritsFrom": "1.20.1", "libraries": ["nonsense", {"name": "other:lib:1.0"}]}"#.as_bytes().to_vec()),
            ..Default::default()
        };
        run(&mut hooks, &inputs).unwrap();
        assert_eq!(hooks.component_versions.len(), 1);
    }

    #[test]
    fn section_matches_qstring() {
        assert_eq!(section("a:b:c", ':', 2, -1), "c");
        assert_eq!(section("net.minecraftforge:forge:1.12.2-14", ':', 2, -1), "1.12.2-14");
        assert_eq!(section("a-b-c", '-', 1, 1), "b");
        assert_eq!(section("no-sep", '-', 1, -1), "sep");
    }
}
