// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/flame/FlameModIndex.cpp` — CurseForge API
//! JSON into the shared data model.
//!
//! `loadBody`/`loadIndexedPackVersion(load_changelog = true)` fetch data over
//! the network in C++ (`api.getModDescription`, `getModFileChangelog`); the
//! port takes the already-fetched body/changelog as parameters instead.

use ely_filesystem::remove_invalid_path_chars;
use ely_json::{get_bool, get_str, get_str_in, get_value,
    require_array, require_in_object, require_integer, require_object, require_string, Result as JsonResult,
};
use ely_modindex::{
    provider_capabilities, side_utils, Dependency, DependencyType, ExtraPackData, IndexedPack, IndexedVersion,
    IndexedVersionType, ModLoaderType, ModLoaderTypes, ResourceProvider, Side,
};
use serde_json::{Map, Value};

/// Mirrors `enumToString(int hash_algorithm)` — 1: sha1, 2: md5, else sha1.
fn enum_to_string(hash_algorithm: i64) -> &'static str {
    match hash_algorithm {
        2 => "md5",
        _ => "sha1",
    }
}

/// Mirrors `FlameMod::loadIndexedPack` (without the Qt-Ui bits).
pub fn load_indexed_pack(pack: &mut IndexedPack, obj: &Map<String, Value>) -> JsonResult<()> {
    pack.provider = Some(ResourceProvider::Flame);
    pack.addon_id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?.to_string();
    pack.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    pack.slug = require_string(require_in_object(obj, "slug", "__placeholder__")?, "Value")?.to_string();
    pack.website_url = get_value(obj, "links")["websiteUrl"].as_str().unwrap_or("").to_string();
    pack.description = get_str(obj, "summary").to_string();

    let logo = &get_value(obj, "logo");
    pack.logo_name = get_str_in(logo, "title").to_string();
    pack.logo_url = get_str_in(logo, "thumbnailUrl").to_string();
    if pack.logo_url.is_empty() {
        pack.logo_url = get_str_in(logo, "url").to_string();
    }

    if let Some(authors) = get_value(obj, "authors").as_array() {
        if !authors.is_empty() {
            pack.authors.clear();
            for author_iter in authors {
                let author = require_object(author_iter, "Value")?;
                pack.authors.push(ely_modindex::ModpackAuthor {
                    name: require_string(require_in_object(author, "name", "__placeholder__")?, "Value")?.to_string(),
                    url: require_string(require_in_object(author, "url", "__placeholder__")?, "Value")?.to_string(),
                });
            }
        }
    }

    pack.extra_data_loaded = false;
    load_urls(pack, obj);
    Ok(())
}

/// Mirrors `FlameMod::loadURLs`.
pub fn load_urls(pack: &mut IndexedPack, obj: &Map<String, Value>) {
    let links = &get_value(obj, "links");
    let chop = |s: &str| s.strip_suffix('/').map(str::to_string).unwrap_or_else(|| s.to_string());
    pack.extra_data.issues_url = chop(get_str_in(links, "issuesUrl"));
    pack.extra_data.source_url = chop(get_str_in(links, "sourceUrl"));
    pack.extra_data.wiki_url = chop(get_str_in(links, "wikiUrl"));
    if !pack.extra_data.body.is_empty() {
        pack.extra_data_loaded = true;
    }
}

/// Mirrors `FlameMod::loadBody(ModPlatform::IndexedPack& pack)` — the C++
/// fetches the description over the network; here it is passed in.
pub fn load_body(pack: &mut IndexedPack, description: &str) {
    pack.extra_data.body = description.to_string();
    if !pack.extra_data.issues_url.is_empty()
        || !pack.extra_data.source_url.is_empty()
        || !pack.extra_data.wiki_url.is_empty()
    {
        pack.extra_data_loaded = true;
    }
}

/// Mirrors `FlameMod::loadIndexedPackVersions` — sorts by RFC 3339 date,
/// descending (string compare, as in the C++).
pub fn load_indexed_pack_versions(pack: &mut IndexedPack, arr: &[Value]) -> JsonResult<()> {
    let mut unsorted: Vec<IndexedVersion> = Vec::new();
    for version_iter in arr {
        let obj = version_iter.as_object().cloned().unwrap_or_default();
        let mut file = load_indexed_pack_version(&obj, None)?;
        if file.addon_id.is_empty() {
            file.addon_id = pack.addon_id.clone();
        }
        // Heuristic: a non-empty fileId means the version parsed.
        if !file.file_id.is_empty() {
            unsorted.push(file);
        }
    }
    // dates are in RFC 3339 format
    unsorted.sort_by(|a, b| b.date.cmp(&a.date));
    pack.versions = unsorted;
    pack.versions_loaded = true;
    Ok(())
}

/// Mirrors `FlameMod::loadIndexedPackVersion` — `changelog` is the value the
/// C++ would fetch from the API when `load_changelog` is set.
pub fn load_indexed_pack_version(
    obj: &Map<String, Value>,
    changelog: Option<&str>,
) -> JsonResult<IndexedVersion> {
    let version_array = require_array(require_in_object(obj, "gameVersions", "__placeholder__")?, "Value")?;

    let mut file = IndexedVersion::default();
    for mc_ver in version_array {
        let s = mc_ver.as_str().unwrap_or("");
        if s.contains('.') {
            file.mc_version.push(s.to_string());
        }
        let loader = s.to_lowercase();
        match loader.as_str() {
            "neoforge" => file.loaders.insert(ModLoaderType::NeoForge),
            "forge" => file.loaders.insert(ModLoaderType::Forge),
            "cauldron" => file.loaders.insert(ModLoaderType::Cauldron),
            "liteloader" => file.loaders.insert(ModLoaderType::LiteLoader),
            "fabric" => file.loaders.insert(ModLoaderType::Fabric),
            "quilt" => file.loaders.insert(ModLoaderType::Quilt),
            "server" | "client" => {
                let parsed = side_utils::from_string(&loader);
                if file.side == Side::NoSide {
                    file.side = parsed;
                } else if file.side != parsed {
                    file.side = Side::UniversalSide;
                }
            }
            _ => {}
        }
    }

    file.addon_id = require_integer(require_in_object(obj, "modId", "__placeholder__")?, "Value")?.to_string();
    file.file_id = require_integer(require_in_object(obj, "id", "__placeholder__")?, "Value")?.to_string();
    file.date = require_string(require_in_object(obj, "fileDate", "__placeholder__")?, "Value")?.to_string();
    file.version = require_string(require_in_object(obj, "displayName", "__placeholder__")?, "Value")?.to_string();
    file.download_url = get_str(obj, "downloadUrl").to_string();
    let name = require_string(require_in_object(obj, "fileName", "__placeholder__")?, "Value")?;
    file.file_name = remove_invalid_path_chars(name, ' ');

    file.version_type = match require_integer(require_in_object(obj, "releaseType", "__placeholder__")?, "Value")? {
        1 => IndexedVersionType::Release,
        2 => IndexedVersionType::Beta,
        3 => IndexedVersionType::Alpha,
        _ => IndexedVersionType::Unknown,
    };

    if let Some(hash_list) = get_value(obj, "hashes").as_array() {
        for h in hash_list {
            let hash_entry = h.as_object().cloned().unwrap_or_default();
            let algo = enum_to_string(get_value(&hash_entry, "algo").as_i64().unwrap_or(1));
            if provider_capabilities::hash_type(ResourceProvider::Flame).contains(&algo) {
                file.hash = require_string(require_in_object(&hash_entry, "value", "__placeholder__")?, "Value")?
                    .to_string();
                file.hash_type = algo.to_string();
                break;
            }
        }
    }

    if let Some(dependencies) = get_value(obj, "dependencies").as_array() {
        for d in dependencies {
            let dep = d.as_object().cloned().unwrap_or_default();
            let dependency = Dependency {
                addon_id: require_integer(require_in_object(&dep, "modId", "__placeholder__")?, "Value")?.to_string(),
                dep_type: match require_integer(
                    require_in_object(&dep, "relationType", "__placeholder__")?,
                    "Value",
                )? {
                    1 => DependencyType::Embedded,     // EmbeddedLibrary
                    2 => DependencyType::Optional,     // OptionalDependency
                    3 => DependencyType::Required,     // RequiredDependency
                    4 => DependencyType::Tool,         // Tool
                    5 => DependencyType::Incompatible, // Incompatible
                    6 => DependencyType::Include,      // Include
                    _ => DependencyType::Unknown,
                },
                version: String::new(),
            };
            file.dependencies.push(dependency);
        }
    }

    if let Some(text) = changelog {
        file.changelog = text.to_string();
    }

    Ok(file)
}

// keep types imported for parity with the C++ header surface
#[allow(unused)]
fn _t(_e: ExtraPackData, _l: ModLoaderTypes) {}

// ---------------------------------------------------------------------------
// PackManifest.h data model (Flame::File / Flame::Manifest)
// ---------------------------------------------------------------------------

/// Mirrors `struct Flame::File`.
#[derive(Debug, Clone)]
pub struct File {
    pub project_id: i64,
    pub file_id: i64,
    /// NOTE: the opposite to 'optional'
    pub required: bool,
    pub pack: ely_modindex::IndexedPack,
    pub version: ely_modindex::IndexedVersion,
    // our
    pub target_folder: String,
    pub resource_type: ely_modindex::ResourceType,
}

impl Default for File {
    fn default() -> Self {
        Self {
            project_id: 0,
            file_id: 0,
            required: true,
            pack: Default::default(),
            version: Default::default(),
            target_folder: "mods".to_string(),
            resource_type: ely_modindex::ResourceType::Unknown,
        }
    }
}

/// Mirrors `struct Flame::Modloader`.
#[derive(Debug, Clone, Default)]
pub struct Modloader {
    pub id: String,
    pub primary: bool,
}

/// Mirrors `struct Flame::Minecraft`.
#[derive(Debug, Clone, Default)]
pub struct Minecraft {
    pub version: String,
    pub libraries: String,
    pub mod_loaders: Vec<Modloader>,
    pub recommended_ram: i64,
}

/// Mirrors `struct Flame::Manifest`.
#[derive(Debug, Clone, Default)]
pub struct Manifest {
    pub manifest_type: String,
    pub manifest_version: i64,
    pub minecraft: Minecraft,
    pub name: String,
    pub version: String,
    pub author: String,
    /// File id -> File
    pub files: std::collections::BTreeMap<i64, File>,
    pub overrides: String,
    pub is_loaded: bool,
}
