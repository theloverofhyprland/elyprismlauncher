// SPDX-License-Identifier: GPL-3.0-only

//! Port of the portable half of `launcher/modplatform/ResourceAPI.cpp`.
//!
//! The NetJob/callback plumbing (`searchProjects`, `getProjectVersions`,
//! `getProjectInfo`, `getDependencyVersion`) stays in C++; what's ported is
//! the data flow inside their `succeeded` handlers:
//! - the version-collection heuristics (addonId fallback, the
//!   `fileId valid && !downloadUrl empty` validity check, date sorting),
//! - the quirk that a parse error mid-collection abandons the loop AND the
//!   sort, returning the partially collected list unsorted,
//! - the dependency-version selection (explicit version -> single object;
//!   loader filter; best = newest after sort),
//! - `getGameVersionsString` / `mapMCVersionToModrinth` (the latter via
//!   the `modrinthapi` port, where it also serves ModrinthAPI.cpp).

use ely_modindex::IndexedVersion;
use serde_json::Value;

/// The per-provider version parser (`loadIndexedPackVersion(obj, type)` in
/// C++); `Err` mirrors a thrown JSONValidationError.
pub type LoadVersionFn<'a> = dyn Fn(&Value) -> Result<IndexedVersion, String> + 'a;

/// Mirrors the collection loop of `ResourceAPI::getProjectVersions`:
/// - `file.addonId` falls back to the pack's addonId when missing,
/// - a version is kept only when `fileId` is valid and `downloadUrl` is
///   non-empty,
/// - the list is sorted by date descending — unless the parser throws, in
///   which case collection stops and the PARTIAL list is returned UNSORTED
///   (the C++ `catch` skips the `std::sort` but still calls on_succeed).
///
/// Returns `(versions, was_sorted)`.
pub fn collect_versions(
    entries: &[Value],
    pack_addon_id: &str,
    load_version: &LoadVersionFn,
) -> (Vec<IndexedVersion>, bool) {
    let mut unsorted: Vec<IndexedVersion> = Vec::new();
    for entry in entries {
        let file = match load_version(entry) {
            Ok(f) => f,
            Err(_) => return (unsorted, false), // catch -> on_succeed(partial, unsorted)
        };
        let mut file = file;
        if file.addon_id.is_empty() {
            file.addon_id = pack_addon_id.to_string();
        }
        // Heuristic to check if the returned value is valid
        if !file.file_id.is_empty() && !file.download_url.is_empty() {
            unsorted.push(file);
        }
    }
    unsorted.sort_by(|a, b| b.date.cmp(&a.date));
    (unsorted, true)
}

/// Mirrors the dependency-version collection of
/// `ResourceAPI::getDependencyVersion`: an explicit `dependency.version`
/// makes the whole response object the single candidate; otherwise the
/// `data` array. Versions are filtered by the loader bitmask (kept when the
/// file declares none or shares a loader with the request), sorted by date,
/// and the front element is the answer.
pub fn collect_dependency_versions(
    doc: &Value,
    dependency_version: &str,
    requested_loaders: ely_modindex::ModLoaderTypes,
    pack_addon_id: &str,
    load_version: &LoadVersionFn,
) -> Result<Option<IndexedVersion>, String> {
    let entries: Vec<Value> = if !dependency_version.is_empty() && doc.is_object() {
        vec![doc.clone()]
    } else if let Some(arr) = doc.get("data").and_then(Value::as_array) {
        arr.clone()
    } else if let Some(arr) = doc.as_array() {
        arr.clone()
    } else {
        Vec::new()
    };
    let mut versions: Vec<IndexedVersion> = Vec::new();
    for entry in &entries {
        let file = load_version(entry)?;
        let mut file = file;
        if file.addon_id.is_empty() {
            file.addon_id = pack_addon_id.to_string();
        }
        // Heuristic: valid file id, and either no declared loaders or an
        // overlap with the requested ones
        if !file.file_id.is_empty() && (file.loaders.0 == 0 || (requested_loaders.0 & file.loaders.0) != 0) {
            versions.push(file);
        }
    }
    versions.sort_by(|a, b| b.date.cmp(&a.date));
    Ok(versions.first().cloned())
}

/// Mirrors `ResourceAPI::getGameVersionsString(mcVersions)`.
pub fn get_game_versions_string(mc_versions: &[String]) -> String {
    let mut s = String::new();
    for ver in mc_versions {
        s += &format!("\"{}\",", ely_modrinthapi::map_mc_version_to_modrinth(ver));
    }
    if !s.is_empty() {
        s.remove(s.len() - 1); // remove last comma
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use ely_modindex::ModLoaderTypes;
    use serde_json::json;

    fn parse_stub(entry: &Value) -> Result<IndexedVersion, String> {
        let obj = entry.as_object().ok_or("not an object")?;
        Ok(IndexedVersion {
            addon_id: obj.get("addonId").and_then(Value::as_str).unwrap_or("").to_string(),
            file_id: obj.get("fileId").and_then(Value::as_str).unwrap_or("").to_string(),
            download_url: obj.get("url").and_then(Value::as_str).unwrap_or("").to_string(),
            date: obj.get("date").and_then(Value::as_str).unwrap_or("").to_string(),
            loaders: ely_modindex::ModLoaderTypes(
                obj.get("loaders").and_then(Value::as_u64).unwrap_or(0) as u16,
            ),
            ..Default::default()
        })
    }

    #[test]
    fn collection_filters_and_sorts_by_date() {
        let entries = vec![
            json!({"fileId": "1", "url": "u", "date": "2020"}),
            json!({"fileId": "", "url": "u", "date": "2025"}),   // no fileId -> skipped
            json!({"fileId": "3", "url": "", "date": "2025"}),   // no url -> skipped
            json!({"fileId": "4", "url": "u", "date": "2024"}),
        ];
        let (versions, sorted) = collect_versions(&entries, "pack1", &parse_stub);
        assert!(sorted);
        assert_eq!(versions.len(), 2);
        assert_eq!(versions[0].date, "2024"); // newest of the kept ones
        // addonId fallback applied
        assert_eq!(versions[0].addon_id, "pack1");
    }

    #[test]
    fn existing_addon_id_is_kept() {
        let entries = vec![json!({"fileId": "1", "url": "u", "date": "2020", "addonId": "orig"})];
        let (versions, _) = collect_versions(&entries, "pack1", &parse_stub);
        assert_eq!(versions[0].addon_id, "orig");
    }

    #[test]
    fn parse_error_returns_partial_unsorted() {
        let entries = vec![
            json!({"fileId": "1", "url": "u", "date": "2020"}),
            json!("not an object"), // parser throws here
            json!({"fileId": "2", "url": "u", "date": "2024"}),
        ];
        let (versions, sorted) = collect_versions(&entries, "p", &parse_stub);
        assert!(!sorted);
        assert_eq!(versions.len(), 1); // collection stopped
        assert_eq!(versions[0].date, "2020");
    }

    #[test]
    fn dependency_explicit_version_takes_whole_object() {
        let doc = json!({"fileId": "9", "url": "u", "date": "2020"});
        let best = collect_dependency_versions(&doc, "1.2.3", ModLoaderTypes::default(), "p", &parse_stub)
            .unwrap()
            .unwrap();
        assert_eq!(best.file_id, "9");
    }

    #[test]
    fn dependency_array_uses_data_and_loader_filter() {
        let doc = json!({"data": [
            {"fileId": "1", "url": "u", "date": "2020"},
            {"fileId": "2", "url": "u", "date": "2021"},
            {"fileId": "3", "url": "u", "date": "2022", "loaders": 4} // Fabric bit, not requested
        ]});
        let mut requested = ModLoaderTypes::default();
        requested.insert(ely_modindex::ModLoaderType::Forge);
        let best = collect_dependency_versions(&doc, "", requested, "p", &parse_stub).unwrap().unwrap();
        assert_eq!(best.file_id, "2"); // 3 filtered out, 2 is newest of the rest
    }

    #[test]
    fn dependency_nothing_matches_returns_none() {
        let doc = json!({"data": [{"fileId": "", "url": "u", "date": "2020"}]});
        let best = collect_dependency_versions(&doc, "", ModLoaderTypes::default(), "p", &parse_stub).unwrap();
        assert!(best.is_none());
    }

    #[test]
    fn game_versions_string_format() {
        assert_eq!(
            get_game_versions_string(&["1.20.1".into(), "1.20.1 Pre-Release 1".into()]),
            "\"1.20.1\",\"1.20.1-pre1\""
        );
        assert_eq!(get_game_versions_string(&[]), "");
    }
}
