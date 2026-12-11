// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/modrinth/ModrinthPackIndex.cpp` and
//! `ModrinthAPI::mapMCVersionFromModrinth` — turning Modrinth API JSON into
//! the shared data model.
//!
//! Faithfulness notes:
//! - `loadIndexedPackVersion` returns an *empty* version on malformed input
//!   in several places; the port returns `None` instead so callers can skip.
//! - `mcVersion` entries are doubled: the Modrinth-mapped name and the raw
//!   API string, so filters can match either (C++ `QList<QString>` pair).

use ely_filesystem::remove_invalid_path_chars;
use ely_json::{
    require_array, require_bool, require_in_object, require_object, require_string, JsonError, Result as JsonResult,
};
use ely_modindex::{
    get_mod_loader_as_string, IndexedPack, IndexedVersion, IndexedVersionType, ModLoaderType, ModLoaderTypes,
    ResourceProvider, Side,
};
use serde_json::{json, Map, Value};

/// Mirrors `Modrinth::shouldDownloadOnSide` (file-local helper).
pub fn should_download_on_side(side: &str) -> bool {
    side == "required" || side == "optional"
}

/// Mirrors `ModrinthAPI::mapMCVersionFromModrinth` — turns Modrinth's
/// `1.20.1-pre1` style into the launcher's `1.20.1 Pre-Release 1`.
pub fn map_mc_version_from_modrinth(v: &str) -> String {
    const PRE_STRING: &str = " Pre-Release ";
    let mut v = v.to_string();
    let pre = v.contains("-pre");
    if pre {
        v = v.replace("-pre", PRE_STRING);
    }
    v = v.replace('-', " ");
    if pre {
        v = v.replace(" Pre Release ", PRE_STRING);
    }
    v
}

fn chop_trailing_slash(s: &str) -> String {
    s.strip_suffix('/').map(str::to_string).unwrap_or_else(|| s.to_string())
}

fn file_suffix(url: &str) -> String {
    url.rsplit(['?', '/']).next().unwrap_or("").rsplit('.').next().unwrap_or("").to_string()
}

/// Mirrors `Modrinth::loadIndexedPack`.
pub fn load_indexed_pack(pack: &mut IndexedPack, obj: &Map<String, Value>) -> JsonResult<()> {
    pack.addon_id = obj["project_id"].as_str().unwrap_or("").to_string();
    if pack.addon_id.is_empty() {
        pack.addon_id = require_string(require_in_object(obj, "id", "__placeholder__")?, "Value")?.to_string();
    }

    pack.provider = Some(ResourceProvider::Modrinth);
    pack.name = require_string(require_in_object(obj, "title", "__placeholder__")?, "Value")?.to_string();

    pack.slug = obj["slug"].as_str().unwrap_or("").to_string();
    pack.website_url = if !pack.slug.is_empty() {
        format!("https://modrinth.com/mod/{}", pack.slug)
    } else {
        String::new()
    };

    pack.description = obj["description"].as_str().unwrap_or("").to_string();

    pack.logo_url = obj["icon_url"].as_str().unwrap_or("").to_string();
    pack.logo_name = format!("{}.{}", obj["slug"].as_str().unwrap_or(""), file_suffix(&pack.logo_url));

    if let Some(author) = obj.get("author").and_then(Value::as_str) {
        // Mirrors ModrinthAPI::getAuthorURL
        pack.authors.push(ely_modindex::ModpackAuthor {
            name: author.to_string(),
            url: format!("https://modrinth.com/user/{author}"),
        });
    }

    let client = should_download_on_side(obj["client_side"].as_str().unwrap_or(""));
    let server = should_download_on_side(obj["server_side"].as_str().unwrap_or(""));
    pack.side = if server && client {
        Side::UniversalSide
    } else if server {
        Side::ServerSide
    } else if client {
        Side::ClientSide
    } else {
        Side::NoSide
    };

    // Modrinth can have more data than what's provided by the basic search
    pack.extra_data_loaded = false;
    Ok(())
}

/// Mirrors `Modrinth::loadExtraPackData`.
pub fn load_extra_pack_data(pack: &mut IndexedPack, obj: &Map<String, Value>) -> JsonResult<()> {
    pack.extra_data.issues_url = chop_trailing_slash(obj["issues_url"].as_str().unwrap_or(""));
    pack.extra_data.source_url = chop_trailing_slash(obj["source_url"].as_str().unwrap_or(""));
    pack.extra_data.wiki_url = chop_trailing_slash(obj["wiki_url"].as_str().unwrap_or(""));
    pack.extra_data.discord_url = chop_trailing_slash(obj["discord_url"].as_str().unwrap_or(""));

    if let Some(donations) = obj["donation_urls"].as_array() {
        for d in donations {
            let d_obj = require_object(d, "Value")?;
            pack.extra_data.donate.push(ely_modindex::DonationData {
                id: d_obj["id"].as_str().unwrap_or("").to_string(),
                platform: d_obj["platform"].as_str().unwrap_or("").to_string(),
                url: d_obj["url"].as_str().unwrap_or("").to_string(),
            });
        }
    }

    pack.extra_data.status = obj["status"].as_str().unwrap_or("").to_string();
    pack.extra_data.body = obj["body"].as_str().unwrap_or("").replace("<br>", "");
    pack.extra_data_loaded = true;
    Ok(())
}

/// Mirrors the loader string accumulation from
/// `Modrinth::loadIndexedPackVersion` — only these six loaders are honored;
/// everything else is ignored (the C++ if-chain, not the reverse map).
fn add_loader(loaders: &mut ModLoaderTypes, loader: &str) {
    let t = match loader {
        "neoforge" => Some(ModLoaderType::NeoForge),
        "forge" => Some(ModLoaderType::Forge),
        "cauldron" => Some(ModLoaderType::Cauldron),
        "liteloader" => Some(ModLoaderType::LiteLoader),
        "fabric" => Some(ModLoaderType::Fabric),
        "quilt" => Some(ModLoaderType::Quilt),
        _ => None,
    };
    if let Some(t) = t {
        loaders.insert(t);
    }
}

/// Mirrors `Modrinth::loadIndexedPackVersion` — `None` mirrors the C++
/// "return {}" early exits (empty game versions, empty files, no url).
pub fn load_indexed_pack_version(
    obj: &Map<String, Value>,
    preferred_hash_type: &str,
    preferred_file_name: &str,
) -> JsonResult<Option<IndexedVersion>> {
    let mut file = IndexedVersion::default();

    file.addon_id = require_string(require_in_object(obj, "project_id", "__placeholder__")?, "Value")?.to_string();
    file.file_id = require_string(require_in_object(obj, "id", "__placeholder__")?, "Value")?.to_string();
    file.date = require_string(require_in_object(obj, "date_published", "__placeholder__")?, "Value")?.to_string();

    let version_array = require_array(require_in_object(obj, "game_versions", "__placeholder__")?, "Value")?;
    if version_array.is_empty() {
        return Ok(None);
    }
    for mc_ver in version_array {
        let raw = mc_ver.as_str().unwrap_or("");
        // double this so we can check both strings when filtering
        file.mc_version.push(map_mc_version_from_modrinth(raw));
        file.mc_version.push(raw.to_string());
    }

    let loaders = require_array(require_in_object(obj, "loaders", "__placeholder__")?, "Value")?;
    for loader in loaders {
        if let Some(s) = loader.as_str() {
            add_loader(&mut file.loaders, s);
        }
    }

    file.version = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    file.version_number =
        require_string(require_in_object(obj, "version_number", "__placeholder__")?, "Value")?.to_string();
    file.version_type = IndexedVersionType::from_string(require_string(
        require_in_object(obj, "version_type", "__placeholder__")?,
        "Value",
    )?);

    if let Some(changelog) = obj.get("changelog") {
        file.changelog = require_string(changelog, "Value")?.to_string();
    }

    if let Some(dependencies) = obj["dependencies"].as_array() {
        for d in dependencies {
            let dep = d.as_object().cloned().unwrap_or_default();
            let dep_type = require_string(require_in_object(&dep, "dependency_type", "__placeholder__")?, "Value")?;
            let dep_type = match dep_type {
                "required" => ely_modindex::DependencyType::Required,
                "optional" => ely_modindex::DependencyType::Optional,
                "incompatible" => ely_modindex::DependencyType::Incompatible,
                "embedded" => ely_modindex::DependencyType::Embedded,
                _ => ely_modindex::DependencyType::Unknown,
            };
            file.dependencies.push(ely_modindex::Dependency {
                addon_id: dep["project_id"].as_str().unwrap_or("").to_string(),
                dep_type,
                version: dep["version_id"].as_str().unwrap_or("").to_string(),
            });
        }
    }

    let files = require_array(require_in_object(obj, "files", "__placeholder__")?, "Value")?;
    if files.is_empty() {
        // This should not happen normally, but check just in case
        return Ok(None);
    }

    // Find correct file (needed in cases where one version may have multiple
    // files); defaults to the last one if there's no primary.
    let mut i = 0usize;
    while i + 1 < files.len() {
        let parent = files[i].as_object().cloned().unwrap_or_default();
        let file_name = require_string(require_in_object(&parent, "filename", "__placeholder__")?, "Value")?;

        if !preferred_file_name.is_empty() && file_name.contains(preferred_file_name) {
            file.is_preferred = true;
            break;
        }
        if require_bool(require_in_object(&parent, "primary", "__placeholder__")?, "Value")? {
            break;
        }
        i += 1;
    }

    let parent = files[i].as_object().cloned().unwrap_or_default();
    if !parent.contains_key("url") {
        return Ok(None);
    }
    file.download_url = require_string(require_in_object(&parent, "url", "__placeholder__")?, "Value")?.to_string();
    let name = require_string(require_in_object(&parent, "filename", "__placeholder__")?, "Value")?;
    file.file_name = remove_invalid_path_chars(name, ' ');
    file.is_preferred =
        require_bool(require_in_object(&parent, "primary", "__placeholder__")?, "Value")? || files.len() == 1;

    let hash_list = require_object(require_in_object(&parent, "hashes", "__placeholder__")?, "Value")?;
    if let Some(h) = hash_list.get(preferred_hash_type) {
        file.hash = require_string(h, "Value")?.to_string();
        file.hash_type = preferred_hash_type.to_string();
    } else {
        for hash_type in ely_modindex::provider_capabilities::hash_type(ResourceProvider::Modrinth) {
            if let Some(h) = hash_list.get(*hash_type) {
                file.hash = require_string(h, "Value")?.to_string();
                file.hash_type = (*hash_type).to_string();
                break;
            }
        }
    }

    Ok(Some(file))
}

/// Convenience used by tests and callers: parse from a serde_json::Value.
pub fn load_indexed_pack_value(pack: &mut IndexedPack, value: &Value) -> JsonResult<()> {
    load_indexed_pack(pack, value.as_object().ok_or(JsonError("not an object".into()))?)
}

// keep the unused-import warning away until Flame-side callers land
#[allow(unused)]
fn _unused(v: Value) -> Value {
    json!(v)
}

// re-exports for the model types used most often
pub use ely_modindex::{get_mod_loader_as_string as loader_to_string, IndexedVersionType as VersionType};

pub mod check_update;
