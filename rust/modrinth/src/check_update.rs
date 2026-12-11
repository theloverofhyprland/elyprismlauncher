// SPDX-License-Identifier: GPL-3.0-only

//! Port of the decision logic in
//! `launcher/modplatform/modrinth/ModrinthCheckUpdate.cpp`.
//!
//! The network/task orchestration (hashing jobs, per-loader API calls,
//! `checkNextLoader` chaining) stays in C++; this module ports the pure
//! decisions of `checkVersionsResponse`: what counts as "an update is
//! available" and what to do for hashes the API could not resolve.

use ely_json::Result as JsonResult;
use ely_modindex::{IndexedVersion, IndexedVersionType, ResourceProvider};
use serde_json::{Map, Value};

/// Mirrors `enum class ResourceStatus` (only what the decision needs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceStatus {
    Installed,
    NotInstalled,
    UpdateAvailable,
}

/// Mirrors `struct ModPlatform::Update` minus the download task handle.
#[derive(Debug, Clone)]
pub struct Update {
    pub name: String,
    pub hash: String,
    pub old_version: String,
    pub new_version: String,
    pub version_type: IndexedVersionType,
    pub changelog: String,
    pub provider: ResourceProvider,
    pub enabled: bool,
}

/// Mirrors the `Resource*` fields the decision logic reads.
#[derive(Debug, Clone)]
pub struct ResourceInfo {
    pub name: String,
    pub hash: String,
    pub slug: String,
    pub project_id: String,
    pub version_number: String,
    pub status: ResourceStatus,
    pub enabled: bool,
}

/// Mirrors `checkVersionsResponse(response, loader)`'s per-hash decisions.
///
/// `response_map` is the parsed API object (hash → project version object);
/// `mappings` mirrors `m_mappings` (hash → resource info) in iteration order.
/// Returns `(updates, unresolved_hashes)` — hashes erased from the map are
/// the ones an update was found (or nothing was found) for; hashes left
/// (empty project objects) stay for the next loader round.
pub fn check_versions_response(
    response_map: &Map<String, Value>,
    mappings: &[(String, ResourceInfo)],
    loader: Option<ely_modindex::ModLoaderTypes>,
    hash_type: &str,
) -> JsonResult<(Vec<Update>, Vec<String>)> {
    let mut updates = Vec::new();
    let mut consumed = Vec::new();

    for (hash, resource) in mappings {
        let Some(project_obj) = response_map.get(hash).and_then(Value::as_object) else {
            // If the returned project is empty, but we have Modrinth
            // metadata, it means this specific version is not available —
            // leave it for the next loader pass.
            continue;
        };
        consumed.push(hash.clone());

        // Sometimes a version may have multiple files, one with "forge" and
        // one with "fabric", so we may want to filter it.
        let mut loader_filter = String::new();
        if let Some(l) = loader {
            if l.0 != 0 {
                let loaders = ely_modindex::mod_loader_types_to_list(l);
                if !loaders.is_empty() {
                    loader_filter = ely_modindex::get_mod_loader_as_string(loaders[0]).to_string();
                }
            }
        }

        // Currently, we rely on a couple heuristics to determine whether an
        // update is actually available:
        // - The file needs to be preferred: it is either the primary file,
        //   or the one found via (explicit) usage of the loader_filter.
        // - The version reported by the JAR differs from the indexed one.
        let Some(project_ver) =
            super::load_indexed_pack_version(project_obj, hash_type, &loader_filter)?
        else {
            continue;
        };
        if project_ver.download_url.is_empty() {
            // "Modrinth mod without download url!"
            continue;
        }

        if (project_ver.hash != *hash && project_ver.is_preferred)
            || resource.status == ResourceStatus::NotInstalled
        {
            let old_version = if resource.version_number.is_empty() {
                match resource.status {
                    ResourceStatus::NotInstalled => "Not installed".to_string(),
                    _ => "Unknown".to_string(),
                }
            } else {
                resource.version_number.clone()
            };

            updates.push(Update {
                name: resource.name.clone(),
                hash: hash.clone(),
                old_version,
                new_version: project_ver.version_number.clone(),
                version_type: project_ver.version_type,
                changelog: project_ver.changelog.clone(),
                provider: ResourceProvider::Modrinth,
                enabled: resource.enabled,
            });
        }
    }

    Ok((updates, consumed))
}

/// Mirrors `checkNextLoader()`'s final report: reason strings for hashes that
/// never resolved, distinguishing mods from other resources.
pub fn unresolved_reason(is_mod: bool) -> &'static str {
    if is_mod {
        "No valid version found for this resource. It's probably unavailable for the current game version / mod loader."
    } else {
        "No valid version found for this resource. It's probably unavailable for the current game version."
    }
}

#[allow(unused)]
fn _typecheck(v: IndexedVersion) -> IndexedVersion {
    v
}
