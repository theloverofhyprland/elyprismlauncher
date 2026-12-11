// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/minecraft/MojangVersionFormat.cpp` and
//! `launcher/minecraft/Rule.cpp` — reading and writing the Mojang
//! (vanilla) version JSON format.
//!
//! Divergences from C++, kept on purpose:
//! - `VersionFile` here carries only the fields this format touches; the
//!   `VersionFile` base class machinery (patches, mojangDownloadbase) stays
//!   in C++.
//! - `releaseTime`/`time` are kept as raw strings plus best-effort epoch
//!   (via `ely_metaformat::parse_iso_epoch`); the C++ normalizes them
//!   through QDateTime on write, the port writes the string back as-is.
//! - `addProblem` messages are stored without `tr()` translation and use a
//!   `{LAUNCHER_NAME}` placeholder instead of `BuildConfig` constants.

use ely_gradlespecifier::GradleSpecifier;
use ely_json::{
    get_str, get_value, get_value_in, require_array, require_in_object, require_integer, require_object,
    require_string, write_string,
};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub const CURRENT_MINIMUM_LAUNCHER_VERSION: i64 = 18;

// ---------------------------------------------------------------------------
// Rule (Rule.cpp)
// ---------------------------------------------------------------------------

/// Mirrors `Rule::Action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Allow,
    Disallow,
    Defer,
}

/// Mirrors `Rule::OS { name, version }`.
#[derive(Debug, Clone, PartialEq)]
pub struct OsRule {
    pub name: String,
    pub version: String,
}

/// Mirrors `class Rule`.
#[derive(Debug, Clone, Default)]
pub struct Rule {
    pub action: Option<Action>,
    pub os: Option<OsRule>,
}

impl Rule {
    /// Mirrors `Rule Rule::fromJson(const QJsonObject&)`.
    pub fn from_json(obj: &Map<String, Value>) -> Rule {
        let mut result = Rule::default();
        match get_str(obj, "action") {
            "allow" => result.action = Some(Action::Allow),
            "disallow" => result.action = Some(Action::Disallow),
            _ => {}
        }
        if get_value(obj, "os").is_object() {
            let os = get_value(obj, "os");
            let name = os.get("name").and_then(Value::as_str);
            if let Some(name) = name {
                result.os = Some(OsRule {
                    name: name.to_string(),
                    version: os.get("version").and_then(Value::as_str).unwrap_or("").to_string(),
                });
            }
        }
        result
    }

    /// Mirrors `QJsonObject Rule::toJson()`.
    pub fn to_json(&self) -> Map<String, Value> {
        let mut result = Map::new();
        match self.action {
            Some(Action::Allow) => {
                result.insert("action".into(), json!("allow"));
            }
            Some(Action::Disallow) => {
                result.insert("action".into(), json!("disallow"));
            }
            _ => {}
        }
        if let Some(os) = &self.os {
            let mut os_obj = Map::new();
            os_obj.insert("name".into(), json!(os.name));
            if !os.version.is_empty() {
                os_obj.insert("version".into(), json!(os.version));
            }
            result.insert("os".into(), Value::Object(os_obj));
        }
        result
    }

    /// Mirrors `Rule::Action Rule::apply(const RuntimeContext&)` —
    /// `classifier_matches` is passed in by the caller.
    pub fn apply(&self, classifier_matches: impl Fn(&str) -> bool) -> Action {
        if let Some(os) = &self.os {
            if !classifier_matches(&os.name) {
                return Action::Defer;
            }
        }
        self.action.unwrap_or(Action::Defer)
    }
}

// ---------------------------------------------------------------------------
// Download infos
// ---------------------------------------------------------------------------

/// Mirrors `struct MojangDownloadInfo`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MojangDownloadInfo {
    pub path: Option<String>,
    pub sha1: String,
    pub url: String,
    pub size: i64,
}

/// Mirrors `struct MojangAssetIndexInfo` (download info + totalSize/id).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MojangAssetIndexInfo {
    pub base: MojangDownloadInfo,
    pub total_size: i64,
    pub id: String,
    pub known: bool,
}

/// Mirrors `struct MojangLibraryDownloadInfo`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MojangLibraryDownloadInfo {
    pub artifact: Option<MojangDownloadInfo>,
    pub classifiers: BTreeMap<String, MojangDownloadInfo>,
}

fn read_download_info(obj: &Map<String, Value>) -> ely_json::Result<MojangDownloadInfo> {
    Ok(MojangDownloadInfo {
        path: obj.get("path").and_then(Value::as_str).map(str::to_string),
        sha1: require_string(require_in_object(obj, "sha1", "__placeholder__")?, "Value")?.to_string(),
        url: require_string(require_in_object(obj, "url", "__placeholder__")?, "Value")?.to_string(),
        size: require_integer(require_in_object(obj, "size", "__placeholder__")?, "Value")?,
    })
}

fn download_info_to_json(info: &MojangDownloadInfo) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(path) = &info.path {
        out.insert("path".into(), json!(path));
    }
    out.insert("sha1".into(), json!(info.sha1));
    out.insert("size".into(), json!(info.size));
    out.insert("url".into(), json!(info.url));
    out
}

/// Mirrors `assetIndexFromJson`.
pub fn asset_index_from_json(obj: &Map<String, Value>) -> ely_json::Result<MojangAssetIndexInfo> {
    let mut out = MojangAssetIndexInfo { base: read_download_info(obj)?, ..Default::default() };
    out.total_size = require_integer(require_in_object(obj, "totalSize", "__placeholder__")?, "Value")?;
    out.id = require_string(require_in_object(obj, "id", "__placeholder__")?, "Value")?.to_string();
    out.known = true;
    Ok(out)
}

/// Mirrors `assetIndexToJson`.
pub fn asset_index_to_json(info: &MojangAssetIndexInfo) -> Map<String, Value> {
    let mut out = download_info_to_json(&info.base);
    out.insert("totalSize".into(), json!(info.total_size));
    out.insert("id".into(), json!(info.id));
    out
}

/// Mirrors `libDownloadInfoFromJson`.
pub fn lib_download_info_from_json(lib_obj: &Map<String, Value>) -> ely_json::Result<MojangLibraryDownloadInfo> {
    let mut out = MojangLibraryDownloadInfo::default();
    let dl_value = get_value(lib_obj, "downloads");
    let dl_obj = require_object(dl_value, "Value")?;
    if let Some(artifact) = dl_obj.get("artifact") {
        out.artifact = Some(read_download_info(require_object(artifact, "Value")?)?);
    }
    if let Some(classifiers) = dl_obj.get("classifiers") {
        let classifiers_obj = require_object(classifiers, "Value")?;
        for (classifier, value) in classifiers_obj {
            out.classifiers.insert(classifier.clone(), read_download_info(require_object(value, "Value")?)?);
        }
    }
    Ok(out)
}

/// Mirrors `libDownloadInfoToJson`.
pub fn lib_download_info_to_json(libinfo: &MojangLibraryDownloadInfo) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(artifact) = &libinfo.artifact {
        out.insert("artifact".into(), Value::Object(download_info_to_json(artifact)));
    }
    if !libinfo.classifiers.is_empty() {
        let mut classifiers_out = Map::new();
        for (key, info) in &libinfo.classifiers {
            classifiers_out.insert(key.clone(), Value::Object(download_info_to_json(info)));
        }
        out.insert("classifiers".into(), Value::Object(classifiers_out));
    }
    out
}

// ---------------------------------------------------------------------------
// Library
// ---------------------------------------------------------------------------

/// Mirrors `enum class ProblemSeverity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemSeverity {
    Error,
    Warning,
}

/// Mirrors the `ProblemContainer` addProblem accumulation.
pub type Problems = Vec<(ProblemSeverity, String)>;

/// Mirrors `class Library` — the fields the Mojang format touches plus the
/// runtime fields set by the OneSix format (hint/filename/displayname);
/// the Mojang JSON reader never fills those (they stay empty).
#[derive(Debug, Clone, Default)]
pub struct Library {
    pub name: GradleSpecifier,
    pub repository_url: String,
    pub has_excludes: bool,
    pub extract_excludes: Vec<String>,
    pub native_classifiers: BTreeMap<String, String>,
    pub rules: Vec<Rule>,
    pub apply_rules: bool,
    pub mojang_downloads: Option<MojangLibraryDownloadInfo>,
    // runtime fields (OneSix format / launcher-set)
    pub hint: String,
    pub absolute_url: String,
    pub filename_override: String,
    pub displayname: String,
    pub storage_prefix: String,
}

impl Library {
    pub fn is_native(&self) -> bool {
        !self.native_classifiers.is_empty()
    }

    /// Mirrors `MojangVersionFormat::libraryFromJson`.
    pub fn from_json(
        problems: &mut Problems,
        lib_obj: &Map<String, Value>,
        filename: &str,
    ) -> ely_json::Result<Library> {
        let Some(raw_name) = lib_obj.get("name").and_then(Value::as_str) else {
            return Err(ely_json::JsonError(format!("{filename}contains a library that doesn't have a 'name' field")));
        };
        let mut out = Library { name: GradleSpecifier::parse(raw_name), ..Default::default() };
        if !out.name.is_valid() {
            problems.push((
                ProblemSeverity::Error,
                format!("Library {raw_name} name is broken and cannot be processed."),
            ));
        }

        out.repository_url = get_str(lib_obj, "url").to_string();
        if let Some(extract) = get_value(lib_obj, "extract").as_object() {
            out.has_excludes = true;
            if let Some(exclude) = extract.get("exclude") {
                for exclude_val in require_array(exclude, "Value")? {
                    out.extract_excludes.push(require_string(exclude_val, "Value")?.to_string());
                }
            }
        }
        if let Some(natives) = get_value(lib_obj, "natives").as_object() {
            for (key, value) in natives {
                if !value.is_string() {
                    // qWarning: contains an invalid native (skipping) — still stored
                }
                out.native_classifiers.insert(key.clone(), value.as_str().unwrap_or("").to_string());
            }
        }
        if let Some(rules) = get_value(lib_obj, "rules").as_array() {
            out.apply_rules = true;
            for rule in rules {
                out.rules.push(Rule::from_json(require_object(rule, "Value")?));
            }
        }
        if get_value(lib_obj, "downloads").is_object() {
            out.mojang_downloads = Some(lib_download_info_from_json(lib_obj)?);
        }
        Ok(out)
    }

    /// Mirrors `MojangVersionFormat::libraryToJson`.
    pub fn to_json(&self) -> Map<String, Value> {
        let mut lib_root = Map::new();
        lib_root.insert("name".into(), json!(self.name.serialize()));
        if !self.repository_url.is_empty() {
            lib_root.insert("url".into(), json!(self.repository_url));
        }
        if self.is_native() {
            let mut native_list = Map::new();
            for (key, value) in &self.native_classifiers {
                native_list.insert(key.clone(), json!(value));
            }
            lib_root.insert("natives".into(), Value::Object(native_list));
            if !self.extract_excludes.is_empty() {
                let excludes: Vec<Value> =
                    self.extract_excludes.iter().map(|e| json!(e)).collect();
                let mut extract = Map::new();
                extract.insert("exclude".into(), Value::Array(excludes));
                lib_root.insert("extract".into(), Value::Object(extract));
            }
        }
        if !self.rules.is_empty() {
            let all_rules: Vec<Value> =
                self.rules.iter().map(|r| Value::Object(r.to_json())).collect();
            lib_root.insert("rules".into(), Value::Array(all_rules));
        }
        if let Some(downloads) = &self.mojang_downloads {
            lib_root.insert("downloads".into(), Value::Object(lib_download_info_to_json(downloads)));
        }
        lib_root
    }
}

// ---------------------------------------------------------------------------
// VersionFile
// ---------------------------------------------------------------------------

/// Mirrors `class VersionFile` — the Mojang-format fields.
#[derive(Debug, Clone, Default)]
pub struct VersionFile {
    pub minecraft_version: String,
    pub main_class: String,
    pub minecraft_arguments: String,
    pub version_type: String,
    pub assets: String,
    pub mojang_asset_index: Option<MojangAssetIndexInfo>,
    pub release_time: String,
    pub release_time_epoch: Option<i64>,
    pub update_time: String,
    pub update_time_epoch: Option<i64>,
    pub minimum_launcher_version: i64,
    pub compatible_java_majors: Vec<i64>,
    pub compatible_java_name: String,
    pub mojang_downloads: BTreeMap<String, MojangDownloadInfo>,
    pub name: String,
    pub uid: String,
    pub version: String,
    pub libraries: Vec<Library>,
    pub problems: Problems,
}

impl VersionFile {
    /// Mirrors VersionFile::addProblem (pub for the OneSix port).
    pub fn add_problem(&mut self, severity: ProblemSeverity, message: String) {
        self.problems.push((severity, message));
    }
}

/// Mirrors `Bits::readString`.
fn read_string(root: &Map<String, Value>, key: &str, variable: &mut String) -> ely_json::Result<()> {
    if let Some(v) = root.get(key) {
        *variable = require_string(v, "Value")?.to_string();
    }
    Ok(())
}

/// Mirrors `MojangVersionFormat::readVersionProperties`.
pub fn read_version_properties(input: &Map<String, Value>, out: &mut VersionFile) -> ely_json::Result<()> {
    read_string(input, "id", &mut out.minecraft_version)?;
    read_string(input, "mainClass", &mut out.main_class)?;
    read_string(input, "minecraftArguments", &mut out.minecraft_arguments)?;
    read_string(input, "type", &mut out.version_type)?;
    read_string(input, "assets", &mut out.assets)?;

    if let Some(asset_index) = input.get("assetIndex") {
        out.mojang_asset_index = Some(asset_index_from_json(require_object(asset_index, "Value")?)?);
    } else if !out.assets.is_empty() {
        out.mojang_asset_index = Some(MojangAssetIndexInfo {
            id: out.assets.clone(),
            known: true,
            ..Default::default()
        });
    }

    out.release_time = get_str(input, "releaseTime").to_string();
    out.release_time_epoch = ely_metaformat_compat::parse_iso_epoch(&out.release_time);
    out.update_time = get_str(input, "time").to_string();
    out.update_time_epoch = ely_metaformat_compat::parse_iso_epoch(&out.update_time);

    if let Some(mlv) = input.get("minimumLauncherVersion") {
        out.minimum_launcher_version = require_integer(mlv, "Value")?;
        if out.minimum_launcher_version > CURRENT_MINIMUM_LAUNCHER_VERSION {
            out.add_problem(
                ProblemSeverity::Warning,
                format!(
                    "The 'minimumLauncherVersion' value of this version ({}) is higher than supported by {{LAUNCHER_NAME}} ({}). It might not work properly!",
                    out.minimum_launcher_version, CURRENT_MINIMUM_LAUNCHER_VERSION
                ),
            );
        }
    }

    if let Some(compatible) = input.get("compatibleJavaMajors") {
        for major in require_array(compatible, "Value")? {
            out.compatible_java_majors.push(require_integer(major, "Value")?);
        }
    }
    if let Some(name) = input.get("compatibleJavaName") {
        out.compatible_java_name = require_string(name, "Value")?.to_string();
    }

    if let Some(downloads) = input.get("downloads") {
        let downloads_obj = require_object(downloads, "Value")?;
        for (classifier, value) in downloads_obj {
            let info = read_download_info(require_object(value, "Value")?)?;
            out.mojang_downloads.insert(classifier.clone(), info);
        }
    }
    Ok(())
}

/// A tiny re-export shim so this crate can reuse the epoch parser without a
/// circular dependency on `ely_metaformat` (which does not depend on us).
mod ely_metaformat_compat {
    pub fn parse_iso_epoch(s: &str) -> Option<i64> {
        ely_metaformat::parse_iso_epoch(s)
    }
}

/// Mirrors `MojangVersionFormat::versionFileFromJson(doc, filename)`.
pub fn version_file_from_json(doc: &Value, filename: &str) -> ely_json::Result<VersionFile> {
    if doc.is_null() {
        return Err(ely_json::JsonError(format!("{filename} is empty or null")));
    }
    let root = require_object(doc, filename)?;
    let mut out = VersionFile::default();
    read_version_properties(root, &mut out)?;

    out.name = "Minecraft".to_string();
    out.uid = "net.minecraft".to_string();
    out.version = out.minecraft_version.clone();

    if let Some(libraries) = root.get("libraries") {
        for lib_val in require_array(libraries, "Value")? {
            let lib_obj = require_object(lib_val, "Value")?;
            let lib = Library::from_json(&mut out.problems, lib_obj, filename)?;
            out.libraries.push(lib);
        }
    }
    Ok(out)
}

/// Mirrors `MojangVersionFormat::writeVersionProperties`.
pub fn write_version_properties(input: &VersionFile, out: &mut Map<String, Value>) {
    write_string(out, "id", &input.minecraft_version);
    write_string(out, "mainClass", &input.main_class);
    write_string(out, "minecraftArguments", &input.minecraft_arguments);
    write_string(out, "type", &input.version_type);
    if !input.release_time.is_empty() {
        write_string(out, "releaseTime", &input.release_time);
    }
    if !input.update_time.is_empty() {
        write_string(out, "time", &input.update_time);
    }
    if input.minimum_launcher_version != -1 {
        out.insert("minimumLauncherVersion".into(), json!(input.minimum_launcher_version));
    }
    write_string(out, "assets", &input.assets);
    if let Some(asset_index) = &input.mojang_asset_index {
        if asset_index.known {
            out.insert("assetIndex".into(), Value::Object(asset_index_to_json(asset_index)));
        }
    }
    if !input.mojang_downloads.is_empty() {
        let mut downloads_out = Map::new();
        for (key, info) in &input.mojang_downloads {
            downloads_out.insert(key.clone(), Value::Object(download_info_to_json(info)));
        }
        out.insert("downloads".into(), Value::Object(downloads_out));
    }
    if !input.compatible_java_majors.is_empty() {
        out.insert("compatibleJavaMajors".into(), json!(input.compatible_java_majors));
    }
    if !input.compatible_java_name.is_empty() {
        write_string(out, "compatibleJavaName", &input.compatible_java_name);
    }
}

/// Mirrors `MojangVersionFormat::versionFileToJson`.
pub fn version_file_to_json(patch: &VersionFile) -> Map<String, Value> {
    let mut root = Map::new();
    write_version_properties(patch, &mut root);
    if !patch.libraries.is_empty() {
        let array: Vec<Value> = patch.libraries.iter().map(|l| Value::Object(l.to_json())).collect();
        root.insert("libraries".into(), Value::Array(array));
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn rule_roundtrip_and_apply() {
        let rule = obj(json!({"action": "allow", "os": {"name": "linux"}}));
        let r = Rule::from_json(&rule);
        assert_eq!(r.apply(|n| n == "linux"), Action::Allow);
        assert_eq!(r.apply(|_| false), Action::Defer);
        // os with empty version drops the field on write
        let written = r.to_json();
        assert_eq!(written["os"]["name"], json!("linux"));
        assert!(written.get("os").and_then(|o| o.get("version")).is_none());
        // unknown action -> no action written
        let unknown = obj(json!({"action": "maybe"}));
        assert!(Rule::from_json(&unknown).to_json().is_empty());
    }

    #[test]
    fn download_info_roundtrip() {
        let dl = obj(json!({"sha1": "abc", "url": "https://x", "size": 5}));
        let info = read_download_info(&dl).unwrap();
        assert_eq!(info.size, 5);
        assert!(info.path.is_none());
        let written = download_info_to_json(&info);
        assert!(written.get("path").is_none());
    }

    #[test]
    fn library_requires_name() {
        let mut problems = Problems::new();
        let bad = obj(json!({"url": "https://x"}));
        assert!(Library::from_json(&mut problems, &bad, "f.json").is_err());
    }

    #[test]
    fn library_roundtrip() {
        let lib = obj(json!({
            "name": "org.lwjgl:lwjgl:3.3.1:natives-linux",
            "rules": [{"action": "allow", "os": {"name": "linux"}}],
            "natives": {"linux": "natives-os"},
            "extract": {"exclude": ["META-INF/"]},
            "downloads": {"artifact": {"sha1": "d", "url": "u", "size": 1}}
        }));
        let mut problems = Problems::new();
        let lib = Library::from_json(&mut problems, &lib, "f.json").unwrap();
        assert!(problems.is_empty());
        assert!(lib.apply_rules);
        assert!(lib.is_native());
        assert_eq!(lib.name.get_file_name(), "lwjgl-3.3.1-natives-linux.jar");
        let written = lib.to_json();
        assert_eq!(written["name"], json!("org.lwjgl:lwjgl:3.3.1:natives-linux"));
        assert_eq!(written["rules"][0]["action"], json!("allow"));
    }

    #[test]
    fn version_file_roundtrip_minimal() {
        let doc = json!({
            "id": "1.20.1",
            "mainClass": "net.minecraft.client.main.Main",
            "type": "release",
            "releaseTime": "2023-06-12T13:25:11",
            "time": "2023-06-12T13:27:00",
            "minimumLauncherVersion": 18,
            "assets": "5",
            "libraries": [{"name": "a.b:c:1.0"}]
        });
        let vf = version_file_from_json(&doc, "1.20.1.json").unwrap();
        assert_eq!(vf.uid, "net.minecraft");
        assert_eq!(vf.minecraft_version, "1.20.1");
        assert_eq!(vf.libraries.len(), 1);
        assert!(vf.problems.is_empty());
        assert_eq!(vf.release_time_epoch, Some(1_686_576_311));
        // assetIndex synthesized from assets id
        assert_eq!(vf.mojang_asset_index.as_ref().unwrap().id, "5");

        let written = version_file_to_json(&vf);
        assert_eq!(written["id"], json!("1.20.1"));
        assert_eq!(written["minimumLauncherVersion"], json!(18));
        assert_eq!(written["libraries"][0]["name"], json!("a.b:c:1.0"));
    }

    #[test]
    fn launcher_version_warning() {
        let doc = json!({"id": "x", "minimumLauncherVersion": 99});
        let vf = version_file_from_json(&doc, "x.json").unwrap();
        assert_eq!(vf.problems.len(), 1);
        assert_eq!(vf.problems[0].0, ProblemSeverity::Warning);
    }

    #[test]
    fn non_object_doc_is_error() {
        assert!(version_file_from_json(&json!([1]), "a.json").is_err());
    }
}
