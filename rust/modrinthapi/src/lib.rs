// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/modrinth/ModrinthAPI.cpp` — the parts the
//! network layer doesn't own: request URLs/bodies (NetJob construction
//! stays in C++), sorting methods, and category parsing.
//! `ResourceAPI::mapMCVersionToModrinth` (from ResourceAPI.cpp) is included
//! since it feeds `latestVersion`/`latestVersions` bodies.

use ely_json::{require_array, require_in_object, require_object, require_string, Result as JsonResult};
use ely_modindex::{get_mod_loader_as_string, ModLoaderType, ModLoaderTypes};
use serde_json::{json, Map, Value};

pub const MODRINTH_PROD_URL: &str = "https://api.modrinth.com/v2";

/// Mirrors `ResourceAPI::SortingMethod`.
#[derive(Debug, Clone)]
pub struct SortingMethod {
    pub index: i32,
    pub name: &'static str,
    pub readable_name: &'static str,
}

/// Mirrors `ModrinthAPI::getModLoaderStrings(types)` — fixed order:
/// NeoForge, Forge, Fabric, Quilt, LiteLoader, DataPack, Babric, BTA,
/// LegacyFabric, Ornithe, Rift.
pub fn get_mod_loader_strings(types: ModLoaderTypes) -> Vec<String> {
    let order = [
        ModLoaderType::NeoForge,
        ModLoaderType::Forge,
        ModLoaderType::Fabric,
        ModLoaderType::Quilt,
        ModLoaderType::LiteLoader,
        ModLoaderType::DataPack,
        ModLoaderType::Babric,
        ModLoaderType::Bta,
        ModLoaderType::LegacyFabric,
        ModLoaderType::Ornithe,
        ModLoaderType::Rift,
    ];
    order
        .iter()
        .filter(|l| types.contains(**l))
        .map(|l| get_mod_loader_as_string(*l).to_string())
        .collect()
}

/// Mirrors `ResourceAPI::mapMCVersionToModrinth`: " Pre-Release " ->
/// "-pre", then spaces -> dashes.
pub fn map_mc_version_to_modrinth(ver: &str) -> String {
    let mut s = ver.replace(" Pre-Release ", "-pre");
    s = s.replace(' ', "-");
    s
}

/// Mirrors `ModrinthAPI::currentVersion(hash, hash_format)` — the request
/// target of `MODRINTH_PROD_URL + "/version_file/%1?algorithm=%2"`.
pub fn current_version_url(hash: &str, hash_format: &str) -> String {
    format!("{MODRINTH_PROD_URL}/version_file/{hash}?algorithm={hash_format}")
}

/// Mirrors `ModrinthAPI::currentVersions(hashes, hash_format)` — the
/// `POST /version_files` body (`setAskRetry(false)` is the NetJob's trait,
/// noted for the C++ side).
pub fn current_versions_body(hashes: &[String], hash_format: &str) -> Vec<u8> {
    let mut body_obj = Map::new();
    ely_json::write_string_list(&mut body_obj, "hashes", hashes);
    ely_json::write_string(&mut body_obj, "algorithm", hash_format);
    Value::Object(body_obj).to_string().into_bytes()
}

/// Mirrors `ModrinthAPI::latestVersion(...)` — `POST
/// /version_file/%1/update?algorithm=%2` with optional loaders and mapped
/// game_versions.
pub fn latest_version(
    hash: &str,
    hash_format: &str,
    mc_versions: Option<&[String]>,
    loaders: Option<ModLoaderTypes>,
) -> (String, Vec<u8>) {
    let mut body_obj = Map::new();
    if let Some(loaders) = loaders {
        ely_json::write_string_list(&mut body_obj, "loaders", &get_mod_loader_strings(loaders));
    }
    if let Some(vers) = mc_versions {
        let game_versions: Vec<String> = vers.iter().map(|v| map_mc_version_to_modrinth(v)).collect();
        ely_json::write_string_list(&mut body_obj, "game_versions", &game_versions);
    }
    let url = format!("{MODRINTH_PROD_URL}/version_file/{hash}/update?algorithm={hash_format}");
    (url, Value::Object(body_obj).to_string().into_bytes())
}

/// Mirrors `ModrinthAPI::latestVersions(...)`.
pub fn latest_versions(
    hashes: &[String],
    hash_format: &str,
    mc_versions: Option<&[String]>,
    loaders: Option<ModLoaderTypes>,
) -> (String, Vec<u8>) {
    let mut body_obj = Map::new();
    ely_json::write_string_list(&mut body_obj, "hashes", hashes);
    ely_json::write_string(&mut body_obj, "algorithm", hash_format);
    if let Some(loaders) = loaders {
        ely_json::write_string_list(&mut body_obj, "loaders", &get_mod_loader_strings(loaders));
    }
    if let Some(vers) = mc_versions {
        let game_versions: Vec<String> = vers.iter().map(|v| map_mc_version_to_modrinth(v)).collect();
        ely_json::write_string_list(&mut body_obj, "game_versions", &game_versions);
    }
    (
        format!("{MODRINTH_PROD_URL}/version_files/update"),
        Value::Object(body_obj).to_string().into_bytes(),
    )
}

/// Mirrors `ModrinthAPI::getMultipleModInfoURL(ids)`.
pub fn get_multiple_mod_info_url(ids: &[String]) -> String {
    format!("{MODRINTH_PROD_URL}/projects?ids=[\"{}\"]", ids.join("\",\""))
}

/// Mirrors `ModrinthAPI::getAuthorURL(name)`.
pub fn get_author_url(name: &str) -> String {
    format!("https://modrinth.com/user/{name}")
}

/// Mirrors `ModrinthAPI::getModCategories()` — the GET target.
pub fn categories_url() -> String {
    format!("{MODRINTH_PROD_URL}/tag/category")
}

/// Mirrors `ModrinthAPI::getSortingMethods()`.
pub fn get_sorting_methods() -> Vec<SortingMethod> {
    vec![
        SortingMethod { index: 1, name: "relevance", readable_name: "Sort by Relevance" },
        SortingMethod { index: 2, name: "downloads", readable_name: "Sort by Downloads" },
        SortingMethod { index: 3, name: "follows", readable_name: "Sort by Follows" },
        SortingMethod { index: 4, name: "newest", readable_name: "Sort by Newest" },
        SortingMethod { index: 5, name: "updated", readable_name: "Sort by Last Updated" },
    ]
}

/// Mirrors `ModPlatform::Category`.
#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub name: String,
    pub id: String,
}

/// Mirrors `ModrinthAPI::loadCategories(response, projectType)`: entries
/// with a mismatching `project_type` are skipped; a JSON parse error or a
/// shape error yields the categories collected so far (empty on total
/// failure — the C++ logs and returns).
pub fn load_categories(response: &[u8], project_type: &str) -> Vec<Category> {
    let doc: Value = match serde_json::from_slice(response) {
        Ok(v) => v,
        Err(_) => return Vec::new(), // qWarning: parse error
    };
    let mut categories = Vec::new();
    let arr = match require_array(&doc, "categories") {
        Ok(a) => a,
        Err(_) => return categories, // qCritical: "Failed to parse response from a version request."
    };
    for val in arr {
        let Ok(cat) = require_object(val, "category") else {
            // JsonException path — same early return
            return categories;
        };
        let name = match require_string(require_in_object(cat, "name", "__placeholder__").unwrap_or(&Value::Null), "name") {
            Ok(n) => n,
            Err(_) => return categories,
        };
        if ely_json::get_value(cat, "project_type").as_str() == Some(project_type) {
            categories.push(Category { name: name.to_string(), id: name.to_string() });
        }
    }
    categories
}

/// Mirrors `ModrinthAPI::loadModCategories(response)`.
pub fn load_mod_categories(response: &[u8]) -> Vec<Category> {
    load_categories(response, "mod")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ely_modindex::ModLoaderType as MLT;

    fn types(list: &[MLT]) -> ModLoaderTypes {
        let mut t = ModLoaderTypes::default();
        for l in list {
            t.insert(*l);
        }
        t
    }

    #[test]
    fn loader_strings_in_declared_order() {
        let t = types(&[MLT::Fabric, MLT::Forge, MLT::Quilt]);
        assert_eq!(get_mod_loader_strings(t), vec!["forge", "fabric", "quilt"]);
        let none = ModLoaderTypes::default();
        assert!(get_mod_loader_strings(none).is_empty());
    }

    #[test]
    fn mc_version_mapping() {
        assert_eq!(map_mc_version_to_modrinth("1.20.1"), "1.20.1");
        assert_eq!(map_mc_version_to_modrinth("1.20.1 Pre-Release 1"), "1.20.1-pre1");
        assert_eq!(map_mc_version_to_modrinth("24w14a Snapshot".replace(" Snapshot", " snapshot").as_str()), "24w14a-snapshot");
    }

    #[test]
    fn request_targets() {
        assert_eq!(
            current_version_url("abc", "sha512"),
            "https://api.modrinth.com/v2/version_file/abc?algorithm=sha512"
        );
        assert_eq!(
            get_multiple_mod_info_url(&["a".into(), "b".into()]),
            "https://api.modrinth.com/v2/projects?ids=[\"a\",\"b\"]"
        );
        assert_eq!(get_author_url("me"), "https://modrinth.com/user/me");
        assert_eq!(categories_url(), "https://api.modrinth.com/v2/tag/category");
    }

    #[test]
    fn bodies_match_json_shape() {
        let body = current_versions_body(&["h1".into(), "h2".into()], "sha1");
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v, json!({"hashes": ["h1", "h2"], "algorithm": "sha1"}));

        let (url, body) = latest_version(
            "h",
            "sha1",
            Some(&["1.20.1".into()]),
            Some(types(&[MLT::Fabric])),
        );
        assert!(url.ends_with("/version_file/h/update?algorithm=sha1"));
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v, json!({"loaders": ["fabric"], "game_versions": ["1.20.1"]}));

        let (url, body) = latest_versions(&["h".into()], "sha512", Some(&["1.20.1 Pre-Release 1".into()]), None);
        assert!(url.ends_with("/version_files/update"));
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v, json!({"hashes": ["h"], "algorithm": "sha512", "game_versions": ["1.20.1-pre1"]}));
    }

    #[test]
    fn sorting_methods_are_the_five_fixed_ones() {
        let m = get_sorting_methods();
        assert_eq!(m.len(), 5);
        assert_eq!(m[0].name, "relevance");
        assert_eq!(m[4].name, "updated");
    }

    #[test]
    fn category_parsing_filters_by_type() {
        let resp = json!([
            {"name": "adventure", "project_type": "mod"},
            {"name": "shader", "project_type": "shader"},
            {"name": "tech", "project_type": "mod"}
        ]);
        let cats = load_mod_categories(resp.to_string().as_bytes());
        assert_eq!(cats.len(), 2);
        assert_eq!(cats[0], Category { name: "adventure".into(), id: "adventure".into() });
        // broken shape -> whatever was collected
        assert!(load_mod_categories(b"not json").is_empty());
        assert!(load_mod_categories(b"[]").is_empty());
    }
}
