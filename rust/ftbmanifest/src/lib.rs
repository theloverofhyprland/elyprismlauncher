// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/ftb/FTBPackManifest.cpp` — the data model
//! of `FTBPackManifest.h` and the `loadModpack`/`loadVersion` parsers.
//! Field-for-field with the C++: `size`/`refreshed`/`url` are soft
//! (`toInt`/`toString` on missing keys yield 0/""), everything else goes
//! through `Json::require*` and fails the load.
//!
//! `safeName` mirrors the C++: strip every non-`[A-Za-z0-9]` char,
//! lowercase, append ".png".

use ely_json::{
    require_array, require_bool, require_in_object, require_integer, require_object,
    require_string, Result as JsonResult,
};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Specs {
    pub id: i64,
    pub minimum: i64,
    pub recommended: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tag {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Art {
    pub id: i64,
    pub url: String,
    pub type_: String,
    pub width: i64,
    pub height: i64,
    pub compressed: bool,
    pub sha1: String,
    pub size: i64,
    pub updated: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Author {
    pub id: i64,
    pub name: String,
    pub type_: String,
    pub website: String,
    pub updated: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VersionInfo {
    pub id: i64,
    pub name: String,
    pub type_: String,
    pub updated: i64,
    pub specs: Specs,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurseForge {
    pub project_id: i64,
    pub file_id: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VersionTarget {
    pub id: i64,
    pub name: String,
    pub type_: String,
    pub version: String,
    pub updated: i64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VersionFile {
    pub id: i64,
    pub type_: String,
    pub path: String,
    pub name: String,
    pub version: String,
    pub url: String,
    pub sha1: String,
    pub size: i64,
    pub client_only: bool,
    pub server_only: bool,
    pub optional: bool,
    pub updated: i64,
    pub curseforge: CurseForge,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Modpack {
    pub id: i64,
    pub name: String,
    pub safe_name: String,
    pub synopsis: String,
    pub description: String,
    pub type_: String,
    pub featured: bool,
    pub installs: i64,
    pub plays: i64,
    pub updated: i64,
    pub refreshed: i64,
    pub art: Vec<Art>,
    pub authors: Vec<Author>,
    pub versions: Vec<VersionInfo>,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Version {
    pub id: i64,
    pub parent: i64,
    pub name: String,
    pub type_: String,
    pub installs: i64,
    pub plays: i64,
    pub updated: i64,
    pub refreshed: i64,
    pub specs: Specs,
    pub targets: Vec<VersionTarget>,
    pub files: Vec<VersionFile>,
}

fn load_specs(s: &mut Specs, obj: &Map<String, Value>) -> JsonResult<()> {
    s.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    s.minimum = require_integer(require_in_object(obj, "minimum", "__placeholder__")?, "Value")?;
    s.recommended =
        require_integer(require_in_object(obj, "recommended", "__placeholder__")?, "Value")?;
    Ok(())
}

fn load_tag(t: &mut Tag, obj: &Map<String, Value>) -> JsonResult<()> {
    t.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    t.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    Ok(())
}

fn load_art(a: &mut Art, obj: &Map<String, Value>) -> JsonResult<()> {
    a.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    a.url = require_string(require_in_object(obj, "url", "__placeholder__")?, "Value")?.to_string();
    a.type_ = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    a.width = require_integer(require_in_object(obj, "width", "__placeholder__")?, "Value")?;
    a.height = require_integer(require_in_object(obj, "height", "__placeholder__")?, "Value")?;
    a.compressed = require_bool(require_in_object(obj, "compressed", "__placeholder__")?, "Value")?;
    a.sha1 = require_string(require_in_object(obj, "sha1", "__placeholder__")?, "Value")?.to_string();
    // a.size = obj["size"].toInt(); — soft
    a.size = ely_json::get_value(obj, "size").as_i64().unwrap_or(0);
    a.updated = require_integer(require_in_object(obj, "updated", "__placeholder__")?, "Value")?;
    Ok(())
}

fn load_author(a: &mut Author, obj: &Map<String, Value>) -> JsonResult<()> {
    a.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    a.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    a.type_ = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    a.website =
        require_string(require_in_object(obj, "website", "__placeholder__")?, "Value")?.to_string();
    a.updated = require_integer(require_in_object(obj, "updated", "__placeholder__")?, "Value")?;
    Ok(())
}

fn load_version_info(v: &mut VersionInfo, obj: &Map<String, Value>) -> JsonResult<()> {
    v.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    v.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    v.type_ = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    v.updated = require_integer(require_in_object(obj, "updated", "__placeholder__")?, "Value")?;
    let specs = require_object(require_in_object(obj, "specs", "__placeholder__")?, "Value")?;
    load_specs(&mut v.specs, specs)
}

/// Mirrors `FTB::loadModpack(m, obj)`.
pub fn load_modpack(m: &mut Modpack, obj: &Map<String, Value>) -> JsonResult<()> {
    m.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    let name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    m.name = name.clone();
    m.safe_name = format!("{}.png", name.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect::<String>());
    m.synopsis =
        require_string(require_in_object(obj, "synopsis", "__placeholder__")?, "Value")?.to_string();
    m.description =
        require_string(require_in_object(obj, "description", "__placeholder__")?, "Value")?.to_string();
    m.type_ = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    m.featured = require_bool(require_in_object(obj, "featured", "__placeholder__")?, "Value")?;
    m.installs = require_integer(require_in_object(obj, "installs", "__placeholder__")?, "Value")?;
    m.plays = require_integer(require_in_object(obj, "plays", "__placeholder__")?, "Value")?;
    m.updated = require_integer(require_in_object(obj, "updated", "__placeholder__")?, "Value")?;
    // m.refreshed = obj["refreshed"].toInt(); — soft
    m.refreshed = ely_json::get_value(obj, "refreshed").as_i64().unwrap_or(0);

    for art_raw in require_array(require_in_object(obj, "art", "__placeholder__")?, "'art'")? {
        let art_obj = require_object(art_raw, "Value")?;
        let mut art = Art::default();
        load_art(&mut art, art_obj)?;
        m.art.push(art);
    }
    for author_raw in require_array(require_in_object(obj, "authors", "__placeholder__")?, "'authors'")? {
        let author_obj = require_object(author_raw, "Value")?;
        let mut author = Author::default();
        load_author(&mut author, author_obj)?;
        m.authors.push(author);
    }
    for version_raw in require_array(require_in_object(obj, "versions", "__placeholder__")?, "'versions'")? {
        let version_obj = require_object(version_raw, "Value")?;
        let mut version = VersionInfo::default();
        load_version_info(&mut version, version_obj)?;
        m.versions.push(version);
    }
    for tag_raw in require_array(require_in_object(obj, "tags", "__placeholder__")?, "'tags'")? {
        let tag_obj = require_object(tag_raw, "Value")?;
        let mut tag = Tag::default();
        load_tag(&mut tag, tag_obj)?;
        m.tags.push(tag);
    }
    // NOTE: the C++ re-reads `updated` at the end (redundant); keep the same
    // final value.
    m.updated = require_integer(require_in_object(obj, "updated", "__placeholder__")?, "Value")?;
    Ok(())
}

fn load_version_target(a: &mut VersionTarget, obj: &Map<String, Value>) -> JsonResult<()> {
    a.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    a.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    a.type_ = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    a.version =
        require_string(require_in_object(obj, "version", "__placeholder__")?, "Value")?.to_string();
    a.updated = require_integer(require_in_object(obj, "updated", "__placeholder__")?, "Value")?;
    Ok(())
}

fn load_version_file(a: &mut VersionFile, obj: &Map<String, Value>) -> JsonResult<()> {
    a.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    a.type_ = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    a.path = require_string(require_in_object(obj, "path", "__placeholder__")?, "Value")?.to_string();
    a.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    a.version =
        require_string(require_in_object(obj, "version", "__placeholder__")?, "Value")?.to_string();
    // a.url = obj["url"].toString(); — optional
    a.url = ely_json::get_str(obj, "url").to_string();
    a.sha1 = require_string(require_in_object(obj, "sha1", "__placeholder__")?, "Value")?.to_string();
    a.size = ely_json::get_value(obj, "size").as_i64().unwrap_or(0);
    a.client_only = require_bool(require_in_object(obj, "clientonly", "__placeholder__")?, "Value")?;
    a.server_only = require_bool(require_in_object(obj, "serveronly", "__placeholder__")?, "Value")?;
    a.optional = require_bool(require_in_object(obj, "optional", "__placeholder__")?, "Value")?;
    a.updated = require_integer(require_in_object(obj, "updated", "__placeholder__")?, "Value")?;
    // obj["curseforge"].toObject() — optional; nested fields soft (toInt)
    let cf = ely_json::get_value(obj, "curseforge");
    if let Some(cf_obj) = cf.as_object() {
        a.curseforge.project_id = cf_obj.get("project").and_then(Value::as_i64).unwrap_or(0);
        a.curseforge.file_id = cf_obj.get("file").and_then(Value::as_i64).unwrap_or(0);
    }
    Ok(())
}

/// Mirrors `FTB::loadVersion(m, obj)`.
pub fn load_version(m: &mut Version, obj: &Map<String, Value>) -> JsonResult<()> {
    m.id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?;
    m.parent = require_integer(require_in_object(obj, "parent", "__placeholder__")?, "Value")?;
    m.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    m.type_ = require_string(require_in_object(obj, "type", "__placeholder__")?, "Value")?.to_string();
    m.installs = require_integer(require_in_object(obj, "installs", "__placeholder__")?, "Value")?;
    m.plays = require_integer(require_in_object(obj, "plays", "__placeholder__")?, "Value")?;
    m.updated = require_integer(require_in_object(obj, "updated", "__placeholder__")?, "Value")?;
    m.refreshed = ely_json::get_value(obj, "refreshed").as_i64().unwrap_or(0);
    let specs = require_object(require_in_object(obj, "specs", "__placeholder__")?, "Value")?;
    load_specs(&mut m.specs, specs)?;
    for target_raw in require_array(require_in_object(obj, "targets", "__placeholder__")?, "'targets'")? {
        let target_obj = require_object(target_raw, "Value")?;
        let mut target = VersionTarget::default();
        load_version_target(&mut target, target_obj)?;
        m.targets.push(target);
    }
    for file_raw in require_array(require_in_object(obj, "files", "__placeholder__")?, "'files'")? {
        let file_obj = require_object(file_raw, "Value")?;
        let mut file = VersionFile::default();
        load_version_file(&mut file, file_obj)?;
        m.files.push(file);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn modpack_obj() -> Value {
        json!({
            "id": 42,
            "name": "Space Pack!",
            "synopsis": "s",
            "description": "d",
            "type": "modpack",
            "featured": true,
            "installs": 100,
            "plays": 200,
            "updated": 1700000000,
            "refreshed": 1690000000,
            "art": [
                {"id": 1, "url": "u", "type": "t", "width": 920, "height": 512, "compressed": false, "sha1": "abc", "size": 10, "updated": 1}
            ],
            "authors": [{"id": 2, "name": "cael", "type": "t", "website": "w", "updated": 2}],
            "versions": [{"id": 3, "name": "1.0.0", "type": "t", "updated": 3, "specs": {"id": 4, "minimum": 8, "recommended": 12}}],
            "tags": [{"id": 5, "name": "tech"}]
        })
    }

    #[test]
    fn modpack_parses_and_sanitizes_name() {
        let obj = modpack_obj();
        let mut m = Modpack::default();
        load_modpack(&mut m, obj.as_object().unwrap()).unwrap();
        assert_eq!(m.id, 42);
        // "Space Pack!" -> "spacepack.png" (spaces and '!' stripped)
        assert_eq!(m.safe_name, "spacepack.png");
        assert_eq!(m.refreshed, 1690000000);
        assert_eq!(m.art.len(), 1);
        assert_eq!(m.art[0].width, 920);
        assert_eq!(m.authors[0].name, "cael");
        assert_eq!(m.versions[0].specs.recommended, 12);
        assert_eq!(m.tags[0].name, "tech");
    }

    #[test]
    fn missing_required_field_fails() {
        let mut obj = modpack_obj();
        if let Value::Object(o) = &mut obj {
            o.remove("synopsis");
        }
        let mut m = Modpack::default();
        assert!(load_modpack(&mut m, obj.as_object().unwrap()).is_err());
    }

    #[test]
    fn version_parses_targets_and_files() {
        let obj = json!({
            "id": 7, "parent": 42, "name": "v1", "type": "t",
            "installs": 1, "plays": 2, "updated": 3, "refreshed": 4,
            "specs": {"id": 8, "minimum": 1, "recommended": 2},
            "targets": [{"id": 9, "name": "net.minecraft", "type": "game", "version": "1.20.1", "updated": 5}],
            "files": [{"id": 10, "type": "mod", "path": "mods/", "name": "x", "version": "1",
                       "sha1": "s", "clientonly": true, "serveronly": false, "optional": false, "updated": 6,
                       "curseforge": {"project": 111, "file": 222}}]
        });
        let mut v = Version::default();
        load_version(&mut v, obj.as_object().unwrap()).unwrap();
        assert_eq!(v.parent, 42);
        assert_eq!(v.targets[0].version, "1.20.1");
        assert_eq!(v.files[0].curseforge.project_id, 111);
        assert_eq!(v.files[0].curseforge.file_id, 222);
        assert!(v.files[0].client_only);
        assert!(!v.files[0].server_only);
    }

    #[test]
    fn optional_file_fields_are_soft() {
        let obj = json!({
            "id": 1, "type": "t", "path": "p", "name": "n", "version": "v",
            "sha1": "s", "clientonly": false, "serveronly": false, "optional": true, "updated": 0
        });
        let mut f = VersionFile::default();
        load_version_file(&mut f, obj.as_object().unwrap()).unwrap();
        assert_eq!(f.url, ""); // missing url -> ""
        assert_eq!(f.size, 0); // missing size -> 0
        assert_eq!(f.curseforge.project_id, 0); // missing curseforge -> zeros
    }
}
