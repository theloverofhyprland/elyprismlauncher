// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/atlauncher/ATLPackManifest.cpp` — the
//! `loadVersion` chain turning an ATLauncher pack version JSON into structs.
//!
//! Every `Json::require*` call maps to its `ely_json` counterpart, so error
//! messages match the C++ launcher. `loadVersionDeletes` follows the same
//! shape as `loadVersionKeeps` (base/target per entry).

use ely_json::{
    get_bool, get_str, require_array, require_bool, require_in_object, require_integer, require_object,
    require_string, Result as JsonResult,
};
use serde_json::{Map, Value};

/// Mirrors `enum class DownloadType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DownloadType {
    Server,
    Browser,
    Direct,
    #[default]
    Unknown,
}

/// Mirrors `enum class ModType` — note the "depandency" typo alias.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModType {
    Root,
    Forge,
    Jar,
    Mods,
    Flan,
    Dependency,
    Ic2Lib,
    DenLib,
    Coremods,
    Mcpc,
    Plugins,
    Extract,
    Decomp,
    TexturePack,
    ResourcePack,
    ShaderPack,
    TexturePackExtract,
    ResourcePackExtract,
    Millenaire,
    #[default]
    Unknown,
}

fn parse_download_type(raw: &str) -> DownloadType {
    match raw {
        "server" => DownloadType::Server,
        "browser" => DownloadType::Browser,
        "direct" => DownloadType::Direct,
        _ => DownloadType::Unknown,
    }
}

fn parse_mod_type(raw: &str) -> ModType {
    match raw {
        "root" => ModType::Root,
        "forge" => ModType::Forge,
        "jar" => ModType::Jar,
        "mods" => ModType::Mods,
        "flan" => ModType::Flan,
        // yes, the typo is part of the wire format
        "dependency" | "depandency" => ModType::Dependency,
        "ic2lib" => ModType::Ic2Lib,
        "denlib" => ModType::DenLib,
        "coremods" => ModType::Coremods,
        "mcpc" => ModType::Mcpc,
        "plugins" => ModType::Plugins,
        "extract" => ModType::Extract,
        "decomp" => ModType::Decomp,
        "texturepack" => ModType::TexturePack,
        "resourcepack" => ModType::ResourcePack,
        "shaderpack" => ModType::ShaderPack,
        "texturepackextract" => ModType::TexturePackExtract,
        "resourcepackextract" => ModType::ResourcePackExtract,
        "millenaire" => ModType::Millenaire,
        _ => ModType::Unknown,
    }
}

#[derive(Debug, Clone, Default)]
pub struct VersionLoader {
    pub loader_type: String,
    pub choose: bool,
    pub latest: bool,
    pub recommended: bool,
    pub version: String,
}

#[derive(Debug, Clone, Default)]
pub struct VersionLibrary {
    pub url: String,
    pub file: String,
    pub md5: String,
    pub download_raw: String,
    pub download: DownloadType,
    pub server: String,
}

#[derive(Debug, Clone, Default)]
pub struct VersionMod {
    pub name: String,
    pub version: String,
    pub url: String,
    pub file: String,
    pub md5: String,
    pub download_raw: String,
    pub download: DownloadType,
    pub type_raw: String,
    pub mod_type: ModType,
    pub extract_to_raw: String,
    pub extract_to: ModType,
    pub extract_folder: String,
    pub decomp_type_raw: String,
    pub decomp_type: ModType,
    pub decomp_file: String,
    pub description: String,
    pub optional: bool,
    pub recommended: bool,
    pub selected: bool,
    pub hidden: bool,
    pub library: bool,
    pub group: String,
    pub depends: Vec<String>,
    pub colour: String,
    pub warning: String,
    pub client: bool,
    // computed
    pub effectively_hidden: bool,
}

#[derive(Debug, Clone, Default)]
pub struct VersionConfigs {
    pub filesize: i64,
    pub sha1: String,
}

#[derive(Debug, Clone, Default)]
pub struct VersionMessages {
    pub install: String,
    pub update: String,
}

#[derive(Debug, Clone, Default)]
pub struct VersionKeep {
    pub base: String,
    pub target: String,
}

#[derive(Debug, Clone, Default)]
pub struct VersionKeeps {
    pub files: Vec<VersionKeep>,
    pub folders: Vec<VersionKeep>,
}

#[derive(Debug, Clone, Default)]
pub struct VersionDelete {
    pub base: String,
}

#[derive(Debug, Clone, Default)]
pub struct VersionDeletes {
    pub files: Vec<VersionDelete>,
}

#[derive(Debug, Clone, Default)]
pub struct PackVersionMainClass {
    pub main_class: String,
    pub depends: String,
}

#[derive(Debug, Clone, Default)]
pub struct PackVersionExtraArguments {
    pub arguments: String,
    pub depends: String,
}

#[derive(Debug, Clone, Default)]
pub struct PackVersion {
    pub version: String,
    pub minecraft: String,
    pub no_configs: bool,
    pub main_class: PackVersionMainClass,
    pub extra_arguments: PackVersionExtraArguments,
    pub loader: VersionLoader,
    pub libraries: Vec<VersionLibrary>,
    pub mods: Vec<VersionMod>,
    pub configs: VersionConfigs,
    pub colours: std::collections::BTreeMap<String, String>,
    pub warnings: std::collections::BTreeMap<String, String>,
    pub messages: VersionMessages,
    pub keeps: VersionKeeps,
    pub deletes: VersionDeletes,
}

fn load_version_loader(p: &mut VersionLoader, obj: &Map<String, Value>) -> JsonResult<()> {
    p.loader_type = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    p.choose = obj["choose"].as_bool().unwrap_or(false);

    let metadata = require_object(require_in_object(obj, "metadata", "__placeholder__")?, "Value")?;
    p.latest = metadata["latest"].as_bool().unwrap_or(false);
    p.recommended = metadata["recommended"].as_bool().unwrap_or(false);

    // Minecraft Forge
    if p.loader_type == "forge" || p.loader_type == "neoforge" {
        p.version = metadata["version"].as_str().unwrap_or("").to_string();
    }
    // Fabric Loader
    if p.loader_type == "fabric" {
        p.version = metadata["loader"].as_str().unwrap_or("").to_string();
    }
    Ok(())
}

fn load_version_library(p: &mut VersionLibrary, obj: &Map<String, Value>) -> JsonResult<()> {
    p.url = require_string(require_in_object(obj, "url", "__placeholder__")?, "Value")?.to_string();
    p.file = require_string(require_in_object(obj, "file", "__placeholder__")?, "Value")?.to_string();
    p.md5 = require_string(require_in_object(obj, "md5", "__placeholder__")?, "Value")?.to_string();
    p.download_raw = require_string(require_in_object(obj, "download", "__placeholder__")?, "Value")?.to_string();
    p.download = parse_download_type(&p.download_raw);
    p.server = obj["server"].as_str().unwrap_or("").to_string();
    Ok(())
}

fn load_version_configs(p: &mut VersionConfigs, obj: &Map<String, Value>) -> JsonResult<()> {
    p.filesize = require_integer(require_in_object(obj, "filesize", "__placeholder__")?, "Value")?;
    p.sha1 = require_string(require_in_object(obj, "sha1", "__placeholder__")?, "Value")?.to_string();
    Ok(())
}

fn load_version_mod(p: &mut VersionMod, obj: &Map<String, Value>) -> JsonResult<()> {
    p.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    p.version = require_string(require_in_object(obj, "version", "__placeholder__")?, "Value")?.to_string();
    p.url = require_string(require_in_object(obj, "url", "__placeholder__")?, "Value")?.to_string();
    p.file = require_string(require_in_object(obj, "file", "__placeholder__")?, "Value")?.to_string();
    p.md5 = obj["md5"].as_str().unwrap_or("").to_string();

    p.download_raw = require_string(require_in_object(obj, "download", "__placeholder__")?, "Value")?.to_string();
    p.download = parse_download_type(&p.download_raw);

    p.type_raw = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    p.mod_type = parse_mod_type(&p.type_raw);

    // This contributes to the Minecraft Forge detection, where we rely on
    // mod.type being "Forge" when the mod represents Forge. Some packs
    // regretfully use "Jar"; correct the type as best we can.
    if p.name == "Minecraft Forge" && p.mod_type == ModType::Jar {
        p.type_raw = "forge".to_string();
        p.mod_type = ModType::Forge;
    }

    if let Some(extract_to) = obj.get("extractTo") {
        p.extract_to_raw = require_string(extract_to, "Value")?.to_string();
        p.extract_to = parse_mod_type(&p.extract_to_raw);
        p.extract_folder = obj["extractFolder"].as_str().unwrap_or("").replace("%s%", "/");
    }

    if let Some(decomp_type) = obj.get("decompType") {
        p.decomp_type_raw = require_string(decomp_type, "Value")?.to_string();
        p.decomp_type = parse_mod_type(&p.decomp_type_raw);
        p.decomp_file = require_string(require_in_object(obj, "decompFile", "__placeholder__")?, "Value")?.to_string();
    }

    p.description = obj["description"].as_str().unwrap_or("").to_string();
    p.optional = obj["optional"].as_bool().unwrap_or(false);
    p.recommended = obj["recommended"].as_bool().unwrap_or(false);
    p.selected = obj["selected"].as_bool().unwrap_or(false);
    p.hidden = obj["hidden"].as_bool().unwrap_or(false);
    p.library = obj["library"].as_bool().unwrap_or(false);
    p.group = obj["group"].as_str().unwrap_or("").to_string();
    if let Some(depends) = obj.get("depends") {
        for d in require_array(depends, "Value")? {
            p.depends.push(require_string(d, "Value")?.to_string());
        }
    }
    p.colour = obj["colour"].as_str().unwrap_or("").to_string();
    p.warning = obj["warning"].as_str().unwrap_or("").to_string();
    p.client = obj["client"].as_bool().unwrap_or(false);

    // computed
    p.effectively_hidden = p.hidden || p.library;
    Ok(())
}

fn load_version_messages(m: &mut VersionMessages, obj: &Map<String, Value>) {
    m.install = obj["install"].as_str().unwrap_or("").to_string();
    m.update = obj["update"].as_str().unwrap_or("").to_string();
}

fn load_version_main_class(m: &mut PackVersionMainClass, obj: &Map<String, Value>) {
    m.main_class = obj["mainClass"].as_str().unwrap_or("").to_string();
    m.depends = obj["depends"].as_str().unwrap_or("").to_string();
}

fn load_version_extra_arguments(a: &mut PackVersionExtraArguments, obj: &Map<String, Value>) {
    a.arguments = obj["arguments"].as_str().unwrap_or("").to_string();
    a.depends = obj["depends"].as_str().unwrap_or("").to_string();
}

fn load_version_keep(obj: &Map<String, Value>) -> JsonResult<VersionKeep> {
    Ok(VersionKeep {
        base: require_string(require_in_object(obj, "base", "__placeholder__")?, "Value")?.to_string(),
        target: require_string(require_in_object(obj, "target", "__placeholder__")?, "Value")?.to_string(),
    })
}

fn load_version_keeps(k: &mut VersionKeeps, obj: &Map<String, Value>) -> JsonResult<()> {
    if let Some(files) = obj.get("files") {
        for keep_raw in require_array(files, "Value")? {
            k.files.push(load_version_keep(require_object(keep_raw, "Value")?)?);
        }
    }
    if let Some(folders) = obj.get("folders") {
        for keep_raw in require_array(folders, "Value")? {
            k.folders.push(load_version_keep(require_object(keep_raw, "Value")?)?);
        }
    }
    Ok(())
}

fn load_version_deletes(d: &mut VersionDeletes, obj: &Map<String, Value>) -> JsonResult<()> {
    if let Some(files) = obj.get("files") {
        for del in require_array(files, "Value")? {
            let o = require_object(del, "Value")?;
            d.files.push(VersionDelete {
                base: require_string(require_in_object(o, "base", "__placeholder__")?, "Value")?.to_string(),
            });
        }
    }
    Ok(())
}

/// Mirrors `void ATLauncher::loadVersion(PackVersion&, QJsonObject&)`.
pub fn load_version(v: &mut PackVersion, obj: &Map<String, Value>) -> JsonResult<()> {
    v.version = require_string(require_in_object(obj, "version", "__placeholder__")?, "Value")?.to_string();
    v.minecraft = require_string(require_in_object(obj, "minecraft", "__placeholder__")?, "Value")?.to_string();
    v.no_configs = obj["noConfigs"].as_bool().unwrap_or(false);

    if let Some(main) = obj.get("mainClass") {
        load_version_main_class(&mut v.main_class, require_object(main, "Value")?);
    }
    if let Some(arguments) = obj.get("extraArguments") {
        load_version_extra_arguments(&mut v.extra_arguments, require_object(arguments, "Value")?);
    }
    if let Some(loader) = obj.get("loader") {
        load_version_loader(&mut v.loader, require_object(loader, "Value")?)?;
    }
    if let Some(libraries) = obj.get("libraries") {
        for library_raw in require_array(libraries, "Value")? {
            let mut target = VersionLibrary::default();
            load_version_library(&mut target, require_object(library_raw, "Value")?)?;
            v.libraries.push(target);
        }
    }
    if let Some(mods) = obj.get("mods") {
        for mod_raw in require_array(mods, "Value")? {
            let mut m = VersionMod::default();
            load_version_mod(&mut m, require_object(mod_raw, "Value")?)?;
            v.mods.push(m);
        }
    }
    if let Some(configs) = obj.get("configs") {
        load_version_configs(&mut v.configs, require_object(configs, "Value")?)?;
    }

    let colour_obj = obj["colours"].as_object().cloned().unwrap_or_default();
    for (key, value) in &colour_obj {
        v.colours.insert(key.clone(), require_string(value, "colour")?.to_string());
    }

    let warnings_obj = obj["warnings"].as_object().cloned().unwrap_or_default();
    for (key, value) in &warnings_obj {
        v.warnings.insert(key.clone(), require_string(value, "warning")?.to_string());
    }

    if let Some(messages) = obj["messages"].as_object() {
        load_version_messages(&mut v.messages, messages);
    }
    if let Some(keeps) = obj["keeps"].as_object() {
        load_version_keeps(&mut v.keeps, keeps)?;
    }
    if let Some(deletes) = obj["deletes"].as_object() {
        load_version_deletes(&mut v.deletes, deletes)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// ATLShareCode.cpp
// ---------------------------------------------------------------------------

/// Mirrors `struct ATLauncher::ShareCodeMod`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareCodeMod {
    pub selected: bool,
    pub name: String,
}

/// Mirrors `struct ATLauncher::ShareCode`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareCode {
    pub pack: String,
    pub version: String,
    pub mods: Vec<ShareCodeMod>,
}

/// Mirrors `struct ATLauncher::ShareCodeResponse`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShareCodeResponse {
    pub error: bool,
    pub code: i64,
    /// present only when the JSON carried a non-null "message"
    pub message: Option<String>,
    pub data: ShareCode,
}

fn load_share_code_mod(m: &mut ShareCodeMod, obj: &Map<String, Value>) -> JsonResult<()> {
    m.selected = require_bool(require_in_object(obj, "selected", "__placeholder__")?, "Value")?;
    m.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    Ok(())
}

fn load_share_code(c: &mut ShareCode, obj: &Map<String, Value>) -> JsonResult<()> {
    c.pack = require_string(require_in_object(obj, "pack", "__placeholder__")?, "Value")?.to_string();
    c.version =
        require_string(require_in_object(obj, "version", "__placeholder__")?, "Value")?.to_string();
    let mods = require_object(require_in_object(obj, "mods", "__placeholder__")?, "Value")?;
    let optional = require_array(require_in_object(mods, "optional", "__placeholder__")?, "Value")?;
    for mod_raw in optional {
        let mod_obj = require_object(mod_raw, "Value")?;
        let mut m = ShareCodeMod::default();
        load_share_code_mod(&mut m, mod_obj)?;
        c.mods.push(m);
    }
    Ok(())
}

/// Mirrors `ATLauncher::loadShareCodeResponse(r, obj)`: `message` is read
/// only when present and non-null; `data` only when `error` is false.
pub fn load_share_code_response(r: &mut ShareCodeResponse, obj: &Map<String, Value>) -> JsonResult<()> {
    r.error = require_bool(require_in_object(obj, "error", "__placeholder__")?, "Value")?;
    r.code = require_integer(require_in_object(obj, "code", "__placeholder__")?, "Value")?;
    let message = ely_json::get_value(obj, "message");
    if message != &Value::Null && obj.contains_key("message") {
        r.message =
            Some(require_string(require_in_object(obj, "message", "__placeholder__")?, "Value")?.to_string());
    }
    if !r.error {
        let data_raw = require_object(require_in_object(obj, "data", "__placeholder__")?, "Value")?;
        load_share_code(&mut r.data, data_raw)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// ATLPackIndex.cpp
// ---------------------------------------------------------------------------

/// Mirrors `enum class ATLauncher::PackType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackType {
    #[default]
    Public,
    Private,
}

/// Mirrors `struct ATLauncher::IndexedVersion`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IndexedVersion {
    pub version: String,
    pub minecraft: String,
}

/// Mirrors `struct ATLauncher::IndexedPack`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IndexedPack {
    pub id: i64,
    pub position: i64,
    pub name: String,
    pub pack_type: PackType,
    pub versions: Vec<IndexedVersion>,
    pub system: bool,
    pub description: String,
    pub safe_name: String,
}

fn load_indexed_version(v: &mut IndexedVersion, obj: &Map<String, Value>) -> JsonResult<()> {
    v.version =
        require_string(require_in_object(obj, "version", "__placeholder__")?, "Value")?.to_string();
    v.minecraft =
        require_string(require_in_object(obj, "minecraft", "__placeholder__")?, "Value")?.to_string();
    Ok(())
}

/// Mirrors `ATLauncher::loadIndexedPack(m, obj)`; `safeName` strips every
/// non-`[A-Za-z0-9]` char, lowercases and appends ".png".
pub fn load_indexed_pack(m: &mut IndexedPack, obj: &Map<String, Value>) -> JsonResult<()> {
    m.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    m.position = require_integer(require_in_object(obj, "position", "__placeholder__")?, "Value")?;
    let name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    m.name = name.clone();
    m.pack_type = if require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")? == "private" {
        PackType::Private
    } else {
        PackType::Public
    };
    for version_raw in require_array(require_in_object(obj, "versions", "__placeholder__")?, "Value")? {
        let version_obj = require_object(version_raw, "Value")?;
        let mut version = IndexedVersion::default();
        load_indexed_version(&mut version, version_obj)?;
        m.versions.push(version);
    }
    // m.system = obj["system"].toBool(); m.description = toString("")
    m.system = ely_json::get_bool(obj, "system");
    m.description = ely_json::get_str(obj, "description").to_string();
    m.safe_name = format!(
        "{}.png",
        name.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect::<String>()
    );
    Ok(())
}

#[cfg(test)]
mod atl_extra_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn share_code_response_success() {
        let obj = json!({
            "error": false, "code": 200,
            "data": {"pack": "pack", "version": "1.0", "mods": {"optional": [
                {"selected": true, "name": "Optifine"}
            ]}}
        });
        let mut r = ShareCodeResponse::default();
        load_share_code_response(&mut r, obj.as_object().unwrap()).unwrap();
        assert!(!r.error);
        assert_eq!(r.code, 200);
        assert_eq!(r.data.pack, "pack");
        assert_eq!(r.data.mods[0].name, "Optifine");
        assert!(r.data.mods[0].selected);
    }

    #[test]
    fn share_code_error_has_no_data_and_message_optional() {
        let obj = json!({"error": true, "code": 404});
        let mut r = ShareCodeResponse::default();
        load_share_code_response(&mut r, obj.as_object().unwrap()).unwrap();
        assert!(r.error);
        assert!(r.message.is_none());
        assert_eq!(r.data, ShareCode::default());
        // with message
        let obj = json!({"error": true, "code": 404, "message": "not found"});
        let mut r = ShareCodeResponse::default();
        load_share_code_response(&mut r, obj.as_object().unwrap()).unwrap();
        assert_eq!(r.message.as_deref(), Some("not found"));
        // null message is skipped too
        let obj = json!({"error": true, "code": 404, "message": null});
        let mut r = ShareCodeResponse::default();
        load_share_code_response(&mut r, obj.as_object().unwrap()).unwrap();
        assert!(r.message.is_none());
    }

    #[test]
    fn indexed_pack_safe_name_and_type() {
        let obj = json!({
            "id": 1, "position": 2, "name": "The 7 Hour Pack!", "type": "private",
            "versions": [{"version": "v1", "minecraft": "1.7.10"}],
            "system": true, "description": "d"
        });
        let mut p = IndexedPack::default();
        load_indexed_pack(&mut p, obj.as_object().unwrap()).unwrap();
        assert_eq!(p.pack_type, PackType::Private);
        assert_eq!(p.safe_name, "the7hourpack.png");
        assert!(p.system);
        assert_eq!(p.versions[0].minecraft, "1.7.10");
        // public fallback
        let mut obj2 = obj.clone();
        obj2["type"] = json!("public");
        let mut p = IndexedPack::default();
        load_indexed_pack(&mut p, obj2.as_object().unwrap()).unwrap();
        assert_eq!(p.pack_type, PackType::Public);
    }

    #[test]
    fn indexed_pack_soft_fields() {
        let obj = json!({"id": 1, "position": 0, "name": "N", "type": "public", "versions": []});
        let mut p = IndexedPack::default();
        load_indexed_pack(&mut p, obj.as_object().unwrap()).unwrap();
        assert!(!p.system);
        assert_eq!(p.description, "");
    }
}
