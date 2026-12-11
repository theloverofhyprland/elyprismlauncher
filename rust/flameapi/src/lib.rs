// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/flame/FlameAPI.cpp` and the URL builders
//! in `FlameAPI.h`. NetJob/QEventLoop wrappers (changelog/description
//! fetching) stay in C++; the port owns the request targets, request
//! bodies, sorting methods, category parsing, the TexturePack version
//! filter, and `getLatestVersion`'s best-match algorithm.

use ely_json::{require_integer, require_object, require_string, Result as JsonResult};
use ely_modindex::{
    has_single_mod_loader_selected, mod_loader_type_from_bits, mod_loader_types_to_list,
    IndexedVersion, ModLoaderType, ModLoaderTypes, ResourceType,
};
use ely_version::Version;
use serde_json::{json, Map, Value};

pub const FLAME_BASE_URL: &str = "https://api.curseforge.com/v1";
/// The hardcoded CurseForge game id.
pub const GAME_ID: i64 = 432;

/// Mirrors `FlameAPI::getClassId(type)` (default falls through to Mod=6).
pub fn get_class_id(t: ResourceType) -> i64 {
    match t {
        ResourceType::ResourcePack => 12,
        ResourceType::ShaderPack => 6552,
        ResourceType::Modpack => 4471,
        ResourceType::DataPack => 6945,
        _ => 6, // Mod and everything else
    }
}

/// Mirrors `FlameAPI::getMappedModLoader(loader)` — unsupported loaders
/// map to 0.
pub fn get_mapped_mod_loader(l: ModLoaderType) -> i64 {
    match l {
        ModLoaderType::Forge => 1,
        ModLoaderType::Cauldron => 2,
        ModLoaderType::LiteLoader => 3,
        ModLoaderType::Fabric => 4,
        ModLoaderType::Quilt => 5,
        ModLoaderType::NeoForge => 6,
        _ => 0, // DataPack, Babric, BTA, LegacyFabric, Ornithe, Rift: not supported
    }
}

/// Mirrors `FlameAPI::getModLoaderStrings(types)` — fixed order
/// NeoForge, Forge, Fabric, Quilt, as mapped numeric strings.
pub fn get_mod_loader_strings(types: ModLoaderTypes) -> Vec<String> {
    let order = [
        ModLoaderType::NeoForge,
        ModLoaderType::Forge,
        ModLoaderType::Fabric,
        ModLoaderType::Quilt,
    ];
    order
        .iter()
        .filter(|l| types.contains(**l))
        .map(|l| get_mapped_mod_loader(*l).to_string())
        .collect()
}

/// Mirrors `FlameAPI::getModLoaderFilters(types)`.
pub fn get_mod_loader_filters(types: ModLoaderTypes) -> String {
    format!("[{}]", get_mod_loader_strings(types).join(","))
}

/// Mirrors `FlameAPI::matchFingerprints` — the POST body (fingerprints as
/// decimal strings) for `POST /fingerprints`.
pub fn match_fingerprints_body(fingerprints: &[u32]) -> Vec<u8> {
    let arr: Vec<String> = fingerprints.iter().map(|fp| fp.to_string()).collect();
    json!({ "fingerprints": arr }).to_string().into_bytes()
}

/// Mirrors `getModFileChangelog`'s request target.
pub fn changelog_url(mod_id: i64, file_id: i64) -> String {
    format!("{FLAME_BASE_URL}/mods/{mod_id}/files/{file_id}/changelog")
}

/// Mirrors `getModDescription`'s request target.
pub fn description_url(mod_id: i64) -> String {
    format!("{FLAME_BASE_URL}/mods/{mod_id}/description")
}

/// Mirrors `getProjects` — `POST /mods` with `{"modIds": [...]}`.
pub fn get_projects_body(addon_ids: &[String]) -> Vec<u8> {
    json!({ "modIds": addon_ids }).to_string().into_bytes()
}

/// Mirrors `getFiles` — `POST /mods/files` with `{"fileIds": [...]}`.
pub fn get_files_body(file_ids: &[String]) -> Vec<u8> {
    json!({ "fileIds": file_ids }).to_string().into_bytes()
}

/// Mirrors `getFile`'s request target.
pub fn file_url(addon_id: &str, file_id: &str) -> String {
    format!("{FLAME_BASE_URL}/mods/{addon_id}/files/{file_id}")
}

/// Mirrors `getCategories(type)`'s request target.
pub fn categories_url(t: ResourceType) -> String {
    format!("{FLAME_BASE_URL}/categories?gameId={GAME_ID}&classId={}", get_class_id(t))
}

/// Mirrors `ResourceAPI::SortingMethod`.
#[derive(Debug, Clone)]
pub struct SortingMethod {
    pub index: i32,
    pub name: &'static str,
    pub readable_name: &'static str,
}

/// Mirrors `FlameAPI::getSortingMethods()`.
pub fn get_sorting_methods() -> Vec<SortingMethod> {
    vec![
        SortingMethod { index: 1, name: "Featured", readable_name: "Sort by Featured" },
        SortingMethod { index: 2, name: "Popularity", readable_name: "Sort by Popularity" },
        SortingMethod { index: 3, name: "LastUpdated", readable_name: "Sort by Last Updated" },
        SortingMethod { index: 4, name: "Name", readable_name: "Sort by Name" },
        SortingMethod { index: 5, name: "Author", readable_name: "Sort by Author" },
        SortingMethod { index: 6, name: "TotalDownloads", readable_name: "Sort by Downloads" },
        SortingMethod { index: 7, name: "Category", readable_name: "Sort by Category" },
        SortingMethod { index: 8, name: "GameVersion", readable_name: "Sort by Game Version" },
    ]
}

/// Mirrors `ModPlatform::Category`.
#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub name: String,
    pub id: String,
}

/// Mirrors `FlameAPI::loadModCategories(response)` — `{name, id}` pairs
/// from the `data` array (id as a decimal string).
pub fn load_mod_categories(response: &[u8]) -> Vec<Category> {
    let doc: Value = match serde_json::from_slice(response) {
        Ok(v) => v,
        Err(_) => return Vec::new(), // qWarning: parse error
    };
    let mut categories = Vec::new();
    let Ok(obj) = require_object(&doc, "categories") else {
        return categories;
    };
    let Ok(arr) = ely_json::require_array(ely_json::get_value(obj, "data"), "'data'") else {
        return categories;
    };
    for val in arr {
        let Ok(cat) = require_object(val, "Value") else {
            return categories;
        };
        let (Ok(id), Ok(name)) = (
            require_integer(ely_json::get_value(cat, "id"), "Value"),
            require_string(ely_json::get_value(cat, "name"), "Value"),
        ) else {
            return categories;
        };
        categories.push(Category { name: name.to_string(), id: id.to_string() });
    }
    categories
}

/// Arguments mirroring `ResourceAPI::SearchArgs` (the fields Flame uses).
pub struct SearchArgs<'a> {
    pub resource_type: ResourceType,
    pub offset: i64,
    pub search: Option<&'a str>,
    pub sorting: Option<i32>,
    pub loaders: Option<ModLoaderTypes>,
    pub category_ids: Option<&'a [String]>,
    pub versions: Option<&'a [String]>,
}

/// Mirrors `FlameAPI::getSearchURL(args)`.
pub fn get_search_url(args: &SearchArgs) -> String {
    let mut get_arguments: Vec<String> = Vec::new();
    get_arguments.push(format!("classId={}", get_class_id(args.resource_type)));
    get_arguments.push(format!("index={}", args.offset));
    get_arguments.push("pageSize=25".into());
    if let Some(search) = args.search {
        get_arguments.push(format!("searchFilter={search}"));
    }
    if let Some(sorting) = args.sorting {
        get_arguments.push(format!("sortField={sorting}"));
    }
    get_arguments.push("sortOrder=desc".into());
    if let Some(loaders) = args.loaders {
        // the DataPack bit is masked out before the check
        let masked = ModLoaderTypes(loaders.0 & !(ModLoaderType::DataPack as u16));
        if masked.0 != 0 {
            get_arguments.push(format!("modLoaderTypes={}", get_mod_loader_filters(masked)));
        }
    }
    if let Some(cats) = args.category_ids {
        if !cats.is_empty() {
            get_arguments.push(format!("categoryIds=[{}]", cats.join(",")));
        }
    }
    if let Some(vers) = args.versions {
        if !vers.is_empty() {
            get_arguments.push(format!("gameVersion={}", vers[0]));
        }
    }
    format!("{FLAME_BASE_URL}/mods/search?gameId={GAME_ID}&{}", get_arguments.join("&"))
}

/// Mirrors `FlameAPI::getVersionsURL(args)`.
pub fn get_versions_url(addon_id: &str, mc_versions: Option<&[String]>, loaders: Option<ModLoaderTypes>) -> String {
    let mut url = format!("{FLAME_BASE_URL}/mods/{addon_id}/files?pageSize=10000");
    if let Some(vers) = mc_versions {
        if !vers.is_empty() {
            url += &format!("&gameVersion={}", vers[0]);
        }
    }
    if let Some(loaders) = loaders {
        if loaders != ModLoaderTypes(ModLoaderType::DataPack as u16)
            && has_single_mod_loader_selected(loaders)
        {
            // static_cast<ModLoaderType>(static_cast<int>(types)) — the raw
            // bitmask reinterpreted as a single loader
            let mapped = get_mapped_mod_loader(mod_loader_type_from_bits(loaders.0).unwrap_or(ModLoaderType::None));
            url += &format!("&modLoaderType={mapped}");
        }
    }
    url
}

/// Mirrors `FlameAPI::getDependencyURL(args)`.
pub fn get_dependency_url(addon_id: &str, mc_version: &str, loader: Option<ModLoaderTypes>) -> String {
    let mut url =
        format!("{FLAME_BASE_URL}/mods/{addon_id}/files?pageSize=10000&gameVersion={mc_version}");
    if let Some(loader) = loader {
        if has_single_mod_loader_selected(loader) {
            let mapped = get_mapped_mod_loader(mod_loader_type_from_bits(loader.0).unwrap_or(ModLoaderType::None));
            url += &format!("&modLoaderType={mapped}");
        }
    }
    url
}

/// Mirrors `FlameAPI::getInfoURL(id)`.
pub fn get_info_url(id: &str) -> String {
    format!("{FLAME_BASE_URL}/mods/{id}")
}

/// Mirrors `FlameAPI::documentToArray` — `obj["data"].toArray()`.
pub fn document_to_array(doc: &Value) -> Vec<Value> {
    doc.get("data").and_then(Value::as_array).cloned().unwrap_or_default()
}

/// Mirrors `FlameAPI::loadIndexedPackVersion(obj, resourceType)`: the
/// FlameMod loader plus the TexturePack filter — texture packs for MC
/// newer than 1.6 are dropped (empty return).
pub fn load_indexed_pack_version(
    obj: &Map<String, Value>,
    resource_type: ResourceType,
) -> JsonResult<Option<IndexedVersion>> {
    let arr = ely_flame::load_indexed_pack_version(obj, None)?;
    if resource_type != ResourceType::TexturePack {
        return Ok(Some(arr));
    }
    let mc_versions = &arr.mc_version;
    if mc_versions.iter().any(|v| Version::new(v) <= Version::new("1.6")) {
        return Ok(Some(arr));
    }
    Ok(None)
}

/// Mirrors `FlameAPI::getLatestVersion(...)`.
///
/// Without `check_loaders`: the newest file by date. Otherwise: the best
/// file per loader, then the first hit among the instance loaders, the
/// pack's loaders, and the no-loader fallback — with the quirk that a
/// no-loader entry wins over a loader-specific one only when it is newer
/// AND the map holds exactly the two entries.
pub fn get_latest_version(
    versions: &[IndexedVersion],
    instance_loaders: &[ModLoaderType],
    mod_loaders: ModLoaderTypes,
    check_loaders: bool,
) -> Option<IndexedVersion> {
    const NO_LOADER: ModLoaderType = ModLoaderType::None;
    if !check_loaders {
        let mut ver: Option<&IndexedVersion> = None;
        for file in versions {
            if ver.map_or(true, |v| file.date > v.date) {
                ver = Some(file);
            }
        }
        return ver.cloned();
    }
    let mut best_match: std::collections::HashMap<ModLoaderType, IndexedVersion> =
        std::collections::HashMap::new();
    let mut check_version = |version: &IndexedVersion, loader: ModLoaderType| {
        match best_match.get(&loader) {
            Some(best) if version.date > best.date => {
                best_match.insert(loader, version.clone());
            }
            Some(_) => {}
            None => {
                best_match.insert(loader, version.clone());
            }
        }
    };
    for file in versions {
        let loaders = mod_loader_types_to_list(file.loaders);
        if loaders.is_empty() {
            check_version(file, NO_LOADER);
        } else {
            for loader in loaders {
                check_version(file, loader);
            }
        }
    }
    let mut current_loaders = instance_loaders.to_vec();
    current_loaders.extend(mod_loader_types_to_list(mod_loaders));
    current_loaders.push(NO_LOADER); // fallback for versions without a loader
    for loader in current_loaders {
        if let Some(best_for_loader) = best_match.get(&loader) {
            if loader != NO_LOADER && best_match.contains_key(&NO_LOADER) && best_match.len() == 2 {
                let best_for_no_loader = &best_match[&NO_LOADER];
                if best_for_no_loader.date > best_for_loader.date {
                    return Some(best_for_no_loader.clone());
                }
            }
            return Some(best_for_loader.clone());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn types(list: &[ModLoaderType]) -> ModLoaderTypes {
        let mut t = ModLoaderTypes::default();
        for l in list {
            t.insert(*l);
        }
        t
    }

    fn ver(date: &str, loaders: ModLoaderTypes) -> IndexedVersion {
        IndexedVersion { date: date.into(), loaders, ..Default::default() }
    }

    #[test]
    fn class_id_table() {
        assert_eq!(get_class_id(ResourceType::Mod), 6);
        assert_eq!(get_class_id(ResourceType::ResourcePack), 12);
        assert_eq!(get_class_id(ResourceType::ShaderPack), 6552);
        assert_eq!(get_class_id(ResourceType::Modpack), 4471);
        assert_eq!(get_class_id(ResourceType::DataPack), 6945);
        assert_eq!(get_class_id(ResourceType::World), 6); // default case
    }

    #[test]
    fn mapped_loaders() {
        assert_eq!(get_mapped_mod_loader(ModLoaderType::Forge), 1);
        assert_eq!(get_mapped_mod_loader(ModLoaderType::Cauldron), 2);
        assert_eq!(get_mapped_mod_loader(ModLoaderType::LiteLoader), 3);
        assert_eq!(get_mapped_mod_loader(ModLoaderType::Fabric), 4);
        assert_eq!(get_mapped_mod_loader(ModLoaderType::Quilt), 5);
        assert_eq!(get_mapped_mod_loader(ModLoaderType::NeoForge), 6);
        assert_eq!(get_mapped_mod_loader(ModLoaderType::Bta), 0);
    }

    #[test]
    fn loader_strings_and_filters() {
        let t = types(&[ModLoaderType::Fabric, ModLoaderType::Forge]);
        assert_eq!(get_mod_loader_strings(t), vec!["1", "4"]); // NeoForge first in order
        assert_eq!(get_mod_loader_filters(t), "[1,4]");
        // DataPack alone masks out to nothing
        let dp = types(&[ModLoaderType::DataPack]);
        assert_eq!(get_mod_loader_strings(dp), Vec::<String>::new());
    }

    #[test]
    fn request_targets_and_bodies() {
        assert_eq!(changelog_url(1, 2), "https://api.curseforge.com/v1/mods/1/files/2/changelog");
        assert_eq!(description_url(5), "https://api.curseforge.com/v1/mods/5/description");
        assert_eq!(file_url("a", "b"), "https://api.curseforge.com/v1/mods/a/files/b");
        assert_eq!(
            categories_url(ResourceType::Mod),
            "https://api.curseforge.com/v1/categories?gameId=432&classId=6"
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&match_fingerprints_body(&[1, 2])).unwrap(),
            json!({"fingerprints": ["1", "2"]})
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&get_projects_body(&["x".into()])).unwrap(),
            json!({"modIds": ["x"]})
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&get_files_body(&["9".into()])).unwrap(),
            json!({"fileIds": ["9"]})
        );
    }

    #[test]
    fn sorting_methods_are_the_eight_fixed_ones() {
        let m = get_sorting_methods();
        assert_eq!(m.len(), 8);
        assert_eq!(m[0].name, "Featured");
        assert_eq!(m[7].name, "GameVersion");
    }

    #[test]
    fn categories_parse_into_name_id_pairs() {
        let resp = json!({"data": [{"id": 1, "name": "Adventure"}, {"id": 2, "name": "Tech"}]});
        let cats = load_mod_categories(resp.to_string().as_bytes());
        assert_eq!(cats, vec![
            Category { name: "Adventure".into(), id: "1".into() },
            Category { name: "Tech".into(), id: "2".into() }
        ]);
        assert!(load_mod_categories(b"not json").is_empty());
    }

    #[test]
    fn search_url_order_and_defaults() {
        let args = SearchArgs {
            resource_type: ResourceType::Mod,
            offset: 50,
            search: Some("jei"),
            sorting: Some(2),
            loaders: Some(types(&[ModLoaderType::Fabric])),
            category_ids: Some(&["1".to_string(), "2".to_string()]),
            versions: Some(&["1.20.1".to_string(), "1.20.2".to_string()]),
        };
        assert_eq!(
            get_search_url(&args),
            "https://api.curseforge.com/v1/mods/search?gameId=432&classId=6&index=50&pageSize=25&\
             searchFilter=jei&sortField=2&sortOrder=desc&modLoaderTypes=[4]&categoryIds=[1,2]&gameVersion=1.20.1"
        );
        // DataPack-only loaders are omitted
        let args = SearchArgs {
            resource_type: ResourceType::Mod,
            offset: 0,
            search: None,
            sorting: None,
            loaders: Some(types(&[ModLoaderType::DataPack])),
            category_ids: None,
            versions: None,
        };
        let url = get_search_url(&args);
        assert!(url.contains("sortOrder=desc"));
        assert!(!url.contains("modLoaderTypes"));
        assert!(url.ends_with("sortOrder=desc"));
    }

    #[test]
    fn versions_and_dependency_urls() {
        assert_eq!(
            get_versions_url("123", Some(&["1.7.10".into()]), Some(types(&[ModLoaderType::Forge]))),
            "https://api.curseforge.com/v1/mods/123/files?pageSize=10000&gameVersion=1.7.10&modLoaderType=1"
        );
        // multiple loaders selected -> no modLoaderType parameter
        assert_eq!(
            get_versions_url("123", None, Some(types(&[ModLoaderType::Forge, ModLoaderType::Fabric]))),
            "https://api.curseforge.com/v1/mods/123/files?pageSize=10000"
        );
        assert_eq!(
            get_dependency_url("7", "1.12.2", None),
            "https://api.curseforge.com/v1/mods/7/files?pageSize=10000&gameVersion=1.12.2"
        );
        assert_eq!(get_info_url("42"), "https://api.curseforge.com/v1/mods/42");
    }

    #[test]
    fn document_to_array_reads_data() {
        let doc = json!({"data": [1, 2]});
        assert_eq!(document_to_array(&doc).len(), 2);
        assert!(document_to_array(&json!({})).is_empty());
    }

    #[test]
    fn texture_pack_filter_keeps_old_versions_only() {
        let obj = json!({
            "id": 1, "modId": 2, "displayName": "t", "fileName": "f", "fileDate": "2024",
            "downloadUrl": "https://x", "gameVersions": ["1.5.2"], "releaseType": 1,
            "hashes": [{"value": "h", "algo": 1}]
        });
        // not a texture pack -> kept
        assert!(load_indexed_pack_version(obj.as_object().unwrap(), ResourceType::Mod)
            .unwrap()
            .is_some());
        // texture pack for 1.5.2 (<= 1.6) -> kept
        assert!(load_indexed_pack_version(obj.as_object().unwrap(), ResourceType::TexturePack)
            .unwrap()
            .is_some());
        // texture pack for 1.20 -> dropped
        let obj = json!({
            "id": 1, "modId": 2, "displayName": "t", "fileName": "f", "fileDate": "2024",
            "downloadUrl": "https://x", "gameVersions": ["1.20.1"], "releaseType": 1,
            "hashes": [{"value": "h", "algo": 1}]
        });
        assert!(load_indexed_pack_version(obj.as_object().unwrap(), ResourceType::TexturePack)
            .unwrap()
            .is_none());
    }

    #[test]
    fn latest_version_without_loader_check_picks_newest() {
        let versions = vec![ver("2020", ModLoaderTypes::default()), ver("2024", ModLoaderTypes::default())];
        assert_eq!(get_latest_version(&versions, &[], ModLoaderTypes::default(), false).unwrap().date, "2024");
        // ties keep the first
        let versions = vec![ver("2024", ModLoaderTypes::default()), ver("2024", ModLoaderTypes::default())];
        assert_eq!(get_latest_version(&versions, &[], ModLoaderTypes::default(), false).unwrap().date, "2024");
    }

    #[test]
    fn latest_version_loader_match_and_fallbacks() {
        let forge = ver("2020", types(&[ModLoaderType::Forge]));
        let fabric = ver("2021", types(&[ModLoaderType::Fabric]));
        let none = ver("2019", ModLoaderTypes::default());
        let versions = vec![forge.clone(), fabric.clone(), none.clone()];

        // instance loader wins
        let got = get_latest_version(&versions, &[ModLoaderType::Forge], ModLoaderTypes::default(), true).unwrap();
        assert_eq!(got.date, "2020");

        // no matching instance loader -> pack loaders used
        let got = get_latest_version(&versions, &[], types(&[ModLoaderType::Fabric]), true).unwrap();
        assert_eq!(got.date, "2021");

        // nothing matches -> no-loader fallback
        let got = get_latest_version(&versions, &[], types(&[ModLoaderType::Quilt]), true).unwrap();
        assert_eq!(got.date, "2019");
    }

    #[test]
    fn latest_version_no_loader_wins_only_when_newer_and_two_entries() {
        // map holds exactly {forge, noLoader}: newer no-loader wins
        let versions = vec![ver("2020", types(&[ModLoaderType::Forge])), ver("2021", ModLoaderTypes::default())];
        let got = get_latest_version(&versions, &[ModLoaderType::Forge], ModLoaderTypes::default(), true).unwrap();
        assert_eq!(got.date, "2021");
        // older no-loader loses
        let versions = vec![ver("2021", types(&[ModLoaderType::Forge])), ver("2020", ModLoaderTypes::default())];
        let got = get_latest_version(&versions, &[ModLoaderType::Forge], ModLoaderTypes::default(), true).unwrap();
        assert_eq!(got.date, "2021");
        // three entries in the map: the size()==2 special case is off
        let versions = vec![
            ver("2020", types(&[ModLoaderType::Forge])),
            ver("2019", types(&[ModLoaderType::Fabric])),
            ver("2021", ModLoaderTypes::default()),
        ];
        let got = get_latest_version(&versions, &[ModLoaderType::Forge], ModLoaderTypes::default(), true).unwrap();
        assert_eq!(got.date, "2020");
    }
}
