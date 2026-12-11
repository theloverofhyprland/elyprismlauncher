// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/meta/JsonFormat.cpp` — the on-disk JSON formats for the
//! metadata cache: index files, version lists and single versions.
//!
//! The C++ functions "merge" parsed data into live `Meta::Index` /
//! `Meta::VersionList` / `Meta::Version` objects (QObject machinery). The
//! port returns plain data structs instead; the callers can merge them.
//!
//! `parseCommonVersion`'s releaseTime is parsed with `Qt::ISODate` and stored
//! as epoch seconds; the port keeps the raw string plus a best-effort epoch
//! via `chrono`-less parsing of the common `yyyy-MM-ddTHH:mm:ss` shape.

use ely_json::{get_bool, get_str, get_value,
    require_array, require_in_object, require_object, require_string, Result as JsonResult,
};
use serde_json::{json, Map, Value};

/// Mirrors `enum class MetadataVersion` (Invalid is the error marker).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataVersion {
    Invalid,
    InitialRelease,
}

impl MetadataVersion {
    pub fn as_int(self) -> i64 {
        match self {
            MetadataVersion::Invalid => -1,
            MetadataVersion::InitialRelease => 1,
        }
    }
}

/// Mirrors `MetadataVersion currentFormatVersion()`.
pub fn current_format_version() -> MetadataVersion {
    MetadataVersion::InitialRelease
}

/// Mirrors `struct Meta::Require` (RequireSet entries).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Require {
    pub uid: String,
    pub equals_version: String,
    pub suggests: String,
}

/// One entry of an index file (`packages` array).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct IndexEntry {
    pub uid: String,
    pub name: String,
    pub sha256: String,
}

/// The data `parseIndexInternal` produces.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParsedIndex {
    pub entries: Vec<IndexEntry>,
}

/// The data `parseCommonVersion` produces.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CommonVersion {
    pub uid: String,
    pub version: String,
    pub release_time: String,
    pub release_time_epoch: Option<i64>,
    pub version_type: String,
    pub recommended: bool,
    pub volatile: bool,
    pub requires: Vec<Require>,
    pub conflicts: Vec<Require>,
    pub sha256: String,
}

/// The data `parseVersionListInternal` produces.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParsedVersionList {
    pub uid: String,
    pub name: String,
    pub versions: Vec<CommonVersion>,
}

/// Mirrors `parseRequires(obj, ptr, keyName)`.
pub fn parse_requires(obj: &Map<String, Value>, key_name: &str) -> JsonResult<Vec<Require>> {
    let Some(field) = obj.get(key_name) else {
        return Ok(Vec::new());
    };
    let array = require_array(field, "Value")?;
    let mut out = Vec::new();
    for req_object in array {
        let req_object = require_object(req_object, "Value")?;
        out.push(Require {
            uid: require_string(require_in_object(req_object, "uid", "__placeholder__")?, "Value")?.to_string(),
            equals_version: get_str(req_object, "equals").to_string(),
            suggests: get_str(req_object, "suggests").to_string(),
        });
    }
    Ok(out)
}

/// Mirrors `serializeRequires(obj, ptr, keyName)` — empty sets are skipped.
pub fn serialize_requires(obj: &mut Map<String, Value>, reqs: &[Require], key_name: &str) {
    if reqs.is_empty() {
        return;
    }
    let arr: Vec<Value> = reqs
        .iter()
        .map(|r| {
            let mut o = Map::new();
            o.insert("uid".into(), json!(r.uid));
            if !r.equals_version.is_empty() {
                o.insert("equals".into(), json!(r.equals_version));
            }
            if !r.suggests.is_empty() {
                o.insert("suggests".into(), json!(r.suggests));
            }
            Value::Object(o)
        })
        .collect();
    obj.insert(key_name.to_string(), Value::Array(arr));
}

/// Mirrors `parseFormatVersion(obj, required)`.
pub fn parse_format_version(obj: &Map<String, Value>, required: bool) -> MetadataVersion {
    let Some(v) = obj.get("formatVersion") else {
        return if required { MetadataVersion::Invalid } else { MetadataVersion::InitialRelease };
    };
    let Some(n) = v.as_f64() else {
        return MetadataVersion::Invalid;
    };
    match n as i64 {
        0 | 1 => MetadataVersion::InitialRelease,
        _ => MetadataVersion::Invalid,
    }
}

/// Mirrors `serializeFormatVersion(obj, version)` — Invalid writes nothing.
pub fn serialize_format_version(obj: &mut Map<String, Value>, version: MetadataVersion) {
    if version == MetadataVersion::Invalid {
        return;
    }
    obj.insert("formatVersion".into(), json!(version.as_int()));
}

/// Mirrors `parseIndexInternal` — entries of the `packages` array.
pub fn parse_index_internal(obj: &Map<String, Value>) -> JsonResult<ParsedIndex> {
    let objects_value = require_in_object(obj, "packages", "__placeholder__")?;
    let objects = require_array(objects_value, "Value")?;
    let mut entries = Vec::with_capacity(objects.len());
    for entry in objects {
        let entry_obj = require_object(entry, "Value")?;
        entries.push(IndexEntry {
            uid: require_string(require_in_object(entry_obj, "uid", "__placeholder__")?, "Value")?.to_string(),
            name: get_str(entry_obj, "name").to_string(),
            sha256: get_str(entry_obj, "sha256").to_string(),
        });
    }
    Ok(ParsedIndex { entries })
}

/// Mirrors `parseCommonVersion(uid, obj)`.
///
/// `Qt::ISODate` here has no timezone marker in meta files, so epoch is
/// computed for the plain `YYYY-MM-DDTHH:MM:SS` shape; otherwise `None`.
pub fn parse_common_version(uid: &str, obj: &Map<String, Value>) -> JsonResult<CommonVersion> {
    let release_time =
        require_string(require_in_object(obj, "releaseTime", "__placeholder__")?, "Value")?.to_string();
    let release_time_epoch = parse_iso_epoch(&release_time);

    let mut version = CommonVersion {
        uid: uid.to_string(),
        version: require_string(require_in_object(obj, "version", "__placeholder__")?, "Value")?.to_string(),
        release_time,
        release_time_epoch,
        ..Default::default()
    };
    version.version_type = get_str(obj, "type").to_string();
    version.recommended = get_bool(obj, "recommended");
    version.volatile = get_bool(obj, "volatile");
    version.requires = parse_requires(obj, "requires")?;
    version.conflicts = parse_requires(obj, "conflicts")?;
    if let Some(sha256) = get_value(obj, "sha256").as_str() {
        if !sha256.is_empty() {
            version.sha256 = sha256.to_string();
        }
    }
    Ok(version)
}

/// Mirrors `parseVersionListInternal`.
pub fn parse_version_list_internal(obj: &Map<String, Value>) -> JsonResult<ParsedVersionList> {
    let uid = require_string(require_in_object(obj, "uid", "__placeholder__")?, "Value")?.to_string();
    let versions_raw = require_array(require_in_object(obj, "versions", "__placeholder__")?, "Value")?;
    let mut versions = Vec::with_capacity(versions_raw.len());
    for v_obj in versions_raw {
        let v_obj = require_object(v_obj, "Value")?;
        // C++ calls setProvidesRecommendations() here — that only marks the
        // list itself as providing recommendations (QObject state), the
        // version's own fields are untouched.
        let version = parse_common_version(&uid, v_obj)?;
        versions.push(version);
    }
    Ok(ParsedVersionList {
        uid,
        name: get_str(obj, "name").to_string(),
        versions,
    })
}

/// Minimal ISO-ish `YYYY-MM-DDTHH:MM:SS[.frac][Z]` → epoch seconds, matching
/// what `QDateTime::fromString(..., Qt::ISODate)` accepts for meta files.
/// Days-from-civil algorithm (Howard Hinnant), no external crates.
/// Public: reused by the Mojang version format port (releaseTime parsing).
pub fn parse_iso_epoch(s: &str) -> Option<i64> {
    let s = s.trim_end_matches('Z');
    let main = s.split(['.', '+']).next()?;
    let mut parts = main.splitn(2, 'T');
    let date = parts.next()?;
    let time = parts.next().unwrap_or("00:00:00");

    let mut d = date.split('-');
    let year: i64 = d.next()?.parse().ok()?;
    let month: i64 = d.next()?.parse().ok()?;
    let day: i64 = d.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    let mut secs = 0i64;
    for (idx, part) in time.split(':').enumerate() {
        let v: i64 = part.parse().ok()?;
        match idx {
            0 => secs += v * 3600,
            1 => secs += v * 60,
            2 => secs += v,
            _ => return None,
        }
    }

    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + secs)
}

/// Mirrors `parseIndex(obj, ptr)` — returns the parsed data, or the
/// "Unknown format version!" error.
pub fn parse_index(obj: &Map<String, Value>) -> JsonResult<ParsedIndex> {
    match parse_format_version(obj, false) {
        MetadataVersion::InitialRelease => parse_index_internal(obj),
        MetadataVersion::Invalid => Err(ely_json::JsonError("Unknown format version!".into())),
    }
}

/// Mirrors `parseVersionList(obj, ptr)`.
pub fn parse_version_list(obj: &Map<String, Value>) -> JsonResult<ParsedVersionList> {
    match parse_format_version(obj, false) {
        MetadataVersion::InitialRelease => parse_version_list_internal(obj),
        MetadataVersion::Invalid => Err(ely_json::JsonError("Unknown format version!".into())),
    }
}

/// Mirrors `parseVersion(obj, ptr)` — the port returns the common version;
/// attaching the `OneSixVersionFormat` file is the caller's job.
pub fn parse_version(obj: &Map<String, Value>) -> JsonResult<CommonVersion> {
    match parse_format_version(obj, false) {
        MetadataVersion::InitialRelease => {
            let uid = require_string(require_in_object(obj, "uid", "__placeholder__")?, "Value")?;
            parse_common_version(uid, obj)
        }
        MetadataVersion::Invalid => Err(ely_json::JsonError("Unknown format version!".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn format_version_roundtrip() {
        let mut o = Map::new();
        serialize_format_version(&mut o, MetadataVersion::InitialRelease);
        assert_eq!(get_value(&o, "formatVersion"), &json!(1));
        assert_eq!(parse_format_version(&o, true), MetadataVersion::InitialRelease);

        // missing + required -> Invalid
        let empty = Map::new();
        assert_eq!(parse_format_version(&empty, true), MetadataVersion::Invalid);
        // missing + optional -> InitialRelease
        assert_eq!(parse_format_version(&empty, false), MetadataVersion::InitialRelease);
        // non-number -> Invalid
        let bad = obj(json!({"formatVersion": "1"}));
        assert_eq!(parse_format_version(&bad, false), MetadataVersion::Invalid);
        // unknown number -> Invalid
        let big = obj(json!({"formatVersion": 2}));
        assert_eq!(parse_format_version(&big, false), MetadataVersion::Invalid);
    }

    #[test]
    fn parse_index_entries() {
        let index = obj(json!({
            "formatVersion": 1,
            "packages": [
                {"uid": "net.minecraft", "name": "Minecraft", "sha256": "abc"},
                {"uid": "org.lwjgl3", "name": "LWJGL 3"}
            ]
        }));
        let parsed = parse_index(&index).unwrap();
        assert_eq!(parsed.entries.len(), 2);
        assert_eq!(parsed.entries[0].uid, "net.minecraft");
        assert_eq!(parsed.entries[0].sha256, "abc");
        assert_eq!(parsed.entries[1].name, "LWJGL 3");
    }

    #[test]
    fn parse_version_list_and_requires() {
        let list = obj(json!({
            "formatVersion": 1,
            "uid": "net.fabricmc.intermediary",
            "name": "Intermediary",
            "versions": [
                {
                    "version": "1.20.1",
                    "releaseTime": "2023-06-12T13:25:11",
                    "type": "release",
                    "recommended": true,
                    "volatile": false,
                    "requires": [{"uid": "net.minecraft", "equals": "1.20.1"}]
                }
            ]
        }));
        let parsed = parse_version_list(&list).unwrap();
        assert_eq!(parsed.uid, "net.fabricmc.intermediary");
        assert_eq!(parsed.versions.len(), 1);
        let v = &parsed.versions[0];
        assert_eq!(v.version, "1.20.1");
        assert!(v.recommended);
        assert_eq!(v.requires.len(), 1);
        assert_eq!(v.requires[0].uid, "net.minecraft");
        assert_eq!(v.requires[0].equals_version, "1.20.1");
        assert_eq!(v.release_time_epoch, Some(1_686_576_311));
    }

    #[test]
    fn serialize_requires_skips_empty_fields() {
        let reqs = vec![Require {
            uid: "net.minecraft".into(),
            equals_version: "1.20".into(),
            suggests: String::new(),
        }];
        let mut o = Map::new();
        serialize_requires(&mut o, &reqs, "requires");
        assert_eq!(get_value(&o, "requires"), &json!([{"uid": "net.minecraft", "equals": "1.20"}]));
        // empty set -> key not written
        let mut empty = Map::new();
        serialize_requires(&mut empty, &[], "requires");
        assert!(empty.is_empty());
    }

    #[test]
    fn unknown_format_version_error() {
        let bad = obj(json!({"formatVersion": 99}));
        assert_eq!(
            parse_index(&bad).unwrap_err().0,
            "Unknown format version!"
        );
    }

    #[test]
    fn iso_epoch_known_values() {
        assert_eq!(parse_iso_epoch("1970-01-01T00:00:00"), Some(0));
        assert_eq!(parse_iso_epoch("2023-06-12T13:25:11"), Some(1_686_576_311));
        assert_eq!(parse_iso_epoch("garbage"), None);
    }
}
