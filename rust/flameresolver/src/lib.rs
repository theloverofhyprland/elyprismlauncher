// SPDX-License-Identifier: GPL-3.0-only

//! Port of the decision logic of
//! `launcher/modplatform/flame/FileResolvingTask.cpp` and the data model of
//! `PackManifest.h` (`Flame::File`, `Flame::Manifest`).
//!
//! The three network steps (getFiles, modrinth currentVersions, getProjects)
//! stay in C++; the port takes their parsed JSON responses and performs the
//! same state updates on the manifest:
//! 1. [`apply_files_response`] — attach versions, collect sha1 hashes of
//!    files whose download URL is not usable (the blocked-projects set),
//! 2. [`apply_modrinth_fallback`] — re-home blocked downloads from Modrinth,
//! 3. [`apply_projects_response`] — attach pack metadata, resource types and
//!    the `saves` target folder for worlds.
//!
//! `QUrl(url, TolerantMode).isValid()` is approximated by
//! [`url_is_usable`]: non-empty and starting with `http://`/`https://`.

use ely_flame::{File, Manifest};
use ely_modindex::ResourceType;
use serde_json::{Map, Value};

/// Mirrors `ModPlatform::ResourceType getResourceType(int classId)` —
/// only Worlds (17) and Mods (6) are recognized; everything else
/// (including the 12/4546/4471/5/4559 fallthroughs) is Unknown.
pub fn get_resource_type(class_id: i64) -> ResourceType {
    match class_id {
        17 => ResourceType::World,
        6 => ResourceType::Mod,
        _ => ResourceType::Unknown,
    }
}

/// Approximation of `QUrl(url, QUrl::TolerantMode).isValid()` for the
/// download URLs the CF API returns: a URL is usable when it carries a
/// scheme we can download from. Empty strings and protocol-relative or
/// malformed URLs are treated as invalid, matching the blocked-file intent.
pub fn url_is_usable(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

/// Mirrors the version-attachment half of `netJobFinished(response)`.
///
/// `data` is the parsed `data` array of the CF files response. On a per-file
/// parse error the C++ fails the whole task; here that surfaces as `Err`.
/// Files with an unusable URL and a sha1 hash have their hashes collected —
/// they are the candidates for the Modrinth fallback.
pub fn apply_files_response(manifest: &mut Manifest, data: &[Value]) -> ely_json::Result<Vec<String>> {
    let mut hashes: Vec<String> = Vec::new();
    for file in data {
        let obj = ely_json::require_object(file, "Value")?;
        let version = ely_flame::load_indexed_pack_version(obj, None)?;
        let file_id: i64 = version.file_id.parse().unwrap_or(0);
        assert!(file_id != 0);
        assert!(manifest.files.contains_key(&file_id));
        let entry = manifest.files.get_mut(&file_id).expect("checked above");
        entry.version = version.clone();

        if !url_is_usable(&version.download_url)
            && version.hash_type == "sha1"
            && !version.hash.is_empty()
        {
            hashes.push(version.hash);
        }
    }
    Ok(hashes)
}

/// Mirrors the fallback block in the modrinth-response handler: for every
/// manifest file with an unusable URL + sha1, look the hash up in the
/// Modrinth response and take its download URL.
///
/// `fallback_enabled` mirrors the `FallbackMRBlockedMods` setting.
pub fn apply_modrinth_fallback(manifest: &mut Manifest, entries: &Map<String, Value>, fallback_enabled: bool) {
    if !fallback_enabled {
        return;
    }
    let ids: Vec<i64> = manifest.files.keys().copied().collect();
    for id in ids {
        let out = manifest.files.get_mut(&id).unwrap();
        if !url_is_usable(&out.version.download_url)
            && out.version.hash_type == "sha1"
            && !out.version.hash.is_empty()
        {
            if let Some(entry) = entries.get(&out.version.hash).and_then(Value::as_object) {
                if let Ok(Some(f)) = ely_modrinth::load_indexed_pack_version(entry, "sha512", "") {
                    // "Found alternative on modrinth"
                    out.version.download_url = f.download_url;
                }
            }
        }
    }
}

/// Mirrors the project-attachment half of `getFlameProjects()`'s response
/// handler: match `data` entries by `id`, load the pack, set the resource
/// type from `classId` and route worlds into `saves`.
pub fn apply_projects_response(manifest: &mut Manifest, data: &[Value]) -> ely_json::Result<()> {
    for entry in data {
        let entry_obj = ely_json::require_object(entry, "Value")?;
        let id = ely_json::require_integer(
            ely_json::require_in_object(entry_obj, "id", "__placeholder__")?,
            "Value",
        )?;
        let Some(file) = manifest.files.get_mut(&id) else {
            continue;
        };
        ely_flame::load_indexed_pack(&mut file.pack, entry_obj)?;
        let class_id = ely_json::require_integer(
            ely_json::require_in_object(entry_obj, "classId", "__placeholder__")?,
            "Value",
        )
        .or_else(|_| {
            ely_json::require_integer(
                ely_json::require_in_object(entry_obj, "modClassId", "__placeholder__")?,
                "Value",
            )
        })?;
        file.resource_type = get_resource_type(class_id);
        if file.resource_type == ResourceType::World {
            file.target_folder = "saves".to_string();
        }
    }
    Ok(())
}

/// Mirrors `FileResolvingTask::executeTask`'s early exit: an empty manifest
/// succeeds without any network work.
pub fn manifest_has_no_files(manifest: &Manifest) -> bool {
    manifest.files.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ely_modindex::IndexedPack;
    use serde_json::json;

    fn manifest() -> Manifest {
        let mut m = Manifest::default();
        m.files.insert(100, File { project_id: 7, file_id: 100, ..Default::default() });
        m.files.insert(200, File { project_id: 8, file_id: 200, ..Default::default() });
        m
    }

    fn file_entry(file_id: i64, project_id: i64, class_id: i64, url: &str, sha1: &str) -> Value {
        json!({
            "id": file_id,
            "modId": project_id,
            "classId": class_id,
            "name": "Pack",
            "slug": "pack",
            "summary": "s",
            "links": {},
            // the CF files endpoint returns version-shaped entries
            "gameVersions": ["1.20.1"],
            "displayName": format!("file-{file_id}"),
            "fileName": format!("file-{file_id}.jar"),
            "fileDate": "2024-01-01T00:00:00",
            "downloadUrl": url,
            "releaseType": 1,
            "hashes": [{"value": sha1, "algo": 1}]
        })
    }

    #[test]
    fn resource_types_match_the_class_table() {
        assert_eq!(get_resource_type(17), ResourceType::World);
        assert_eq!(get_resource_type(6), ResourceType::Mod);
        // the fallthrough cases are all Unknown
        assert_eq!(get_resource_type(12), ResourceType::Unknown);
        assert_eq!(get_resource_type(4546), ResourceType::Unknown);
        assert_eq!(get_resource_type(4471), ResourceType::Unknown);
        assert_eq!(get_resource_type(5), ResourceType::Unknown);
        assert_eq!(get_resource_type(4559), ResourceType::Unknown);
        assert_eq!(get_resource_type(999), ResourceType::Unknown);
    }

    #[test]
    fn files_response_attaches_versions_and_collects_blocked() {
        let mut m = manifest();
        let data = vec![
            file_entry(100, 7, 6, "https://media.forgecdn.net/a.jar", "hash100"),
            file_entry(200, 8, 6, "", "hash200"), // no URL -> blocked candidate
        ];
        let blocked = apply_files_response(&mut m, &data).unwrap();
        assert_eq!(m.files[&100].version.version, "file-100");
        assert_eq!(m.files[&200].version.version, "file-200");
        assert_eq!(blocked, vec!["hash200".to_string()]);
    }

    #[test]
    fn modrinth_fallback_rehomes_blocked_downloads() {
        let mut m = manifest();
        let data = vec![file_entry(200, 8, 6, "", "hash200")];
        let _ = apply_files_response(&mut m, &data).unwrap();

        let entries = json!({
            "hash200": {
                "project_id": "abc",
                "id": "v1",
                "date_published": "2024-01-01",
                "name": "n", "version_number": "1.0", "version_type": "release",
                "game_versions": ["1.20.1"], "loaders": ["forge"],
                "files": [{"primary": true, "filename": "alt.jar", "url": "https://cdn.modrinth.net/alt.jar", "hashes": {"sha1": "x"}}]
            }
        });
        apply_modrinth_fallback(&mut m, entries.as_object().unwrap(), true);
        assert_eq!(m.files[&200].version.download_url, "https://cdn.modrinth.net/alt.jar");

        // disabled fallback leaves the URL alone
        let mut m2 = manifest();
        let _ = apply_files_response(&mut m2, &data).unwrap();
        apply_modrinth_fallback(&mut m2, entries.as_object().unwrap(), false);
        assert_eq!(m2.files[&200].version.download_url, "");
    }

    #[test]
    fn projects_response_sets_type_and_saves_folder() {
        let mut m = manifest();
        let data = vec![
            file_entry(100, 7, 17, "https://x", "h"), // world
            file_entry(200, 8, 6, "https://x", "h"),  // mod
        ];
        // the response objects for getProjects are the same shape
        let data = vec![file_entry(100, 7, 17, "", ""), file_entry(200, 8, 6, "", "")];
        let _ = apply_files_response(&mut m, &data).unwrap();

        let projects = vec![file_entry(100, 7, 17, "", ""), file_entry(200, 8, 6, "", "")];
        apply_projects_response(&mut m, &projects).unwrap();
        assert_eq!(m.files[&100].resource_type, ResourceType::World);
        assert_eq!(m.files[&100].target_folder, "saves");
        assert_eq!(m.files[&200].resource_type, ResourceType::Mod);
        assert_eq!(m.files[&200].target_folder, "mods");
        // pack metadata was attached
        let p: &IndexedPack = &m.files[&200].pack;
        assert_eq!(p.provider, Some(ely_modindex::ResourceProvider::Flame));
    }

    #[test]
    fn empty_manifest_succeeds_immediately() {
        let m = Manifest::default();
        assert!(manifest_has_no_files(&m));
        assert!(!manifest_has_no_files(&manifest()));
    }

    #[test]
    fn url_usability_check() {
        assert!(url_is_usable("https://media.forgecdn.net/a.jar"));
        assert!(url_is_usable("http://x/y"));
        assert!(!url_is_usable(""));
        assert!(!url_is_usable("//media.forgecdn.net/a.jar"));
        assert!(!url_is_usable("ftp://x"));
    }
}
