// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/technic/SolderPackManifest.cpp` — the
//! Solder API pack and pack-build models.
//!
//! Quirk kept: `PackBuildMod::version` is soft
//! (`obj["version"].toString("")`), everything else is `require*`.

use ely_json::{require_array, require_in_object, require_object, require_string, Result as JsonResult};
use serde_json::{Map, Value};

/// Mirrors `struct TechnicSolder::Pack`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pack {
    pub recommended: String,
    pub latest: String,
    pub builds: Vec<String>,
}

/// Mirrors `struct TechnicSolder::PackBuildMod`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackBuildMod {
    pub name: String,
    pub version: String,
    pub md5: String,
    pub url: String,
}

/// Mirrors `struct TechnicSolder::PackBuild`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackBuild {
    pub minecraft: String,
    pub mods: Vec<PackBuildMod>,
}

/// Mirrors `TechnicSolder::loadPack(v, obj)`.
pub fn load_pack(v: &mut Pack, obj: &Map<String, Value>) -> JsonResult<()> {
    v.recommended =
        require_string(require_in_object(obj, "recommended", "__placeholder__")?, "Value")?.to_string();
    v.latest = require_string(require_in_object(obj, "latest", "__placeholder__")?, "Value")?.to_string();
    for build_raw in require_array(require_in_object(obj, "builds", "__placeholder__")?, "Value")? {
        v.builds.push(require_string(build_raw, "Value")?.to_string());
    }
    Ok(())
}

fn load_pack_build_mod(b: &mut PackBuildMod, obj: &Map<String, Value>) -> JsonResult<()> {
    b.name = require_string(require_in_object(obj, "name", "__placeholder__")?, "Value")?.to_string();
    // b.version = obj["version"].toString(""); — soft
    b.version = ely_json::get_str(obj, "version").to_string();
    b.md5 = require_string(require_in_object(obj, "md5", "__placeholder__")?, "Value")?.to_string();
    b.url = require_string(require_in_object(obj, "url", "__placeholder__")?, "Value")?.to_string();
    Ok(())
}

/// Mirrors `TechnicSolder::loadPackBuild(v, obj)`.
pub fn load_pack_build(v: &mut PackBuild, obj: &Map<String, Value>) -> JsonResult<()> {
    v.minecraft =
        require_string(require_in_object(obj, "minecraft", "__placeholder__")?, "Value")?.to_string();
    for mod_raw in require_array(require_in_object(obj, "mods", "__placeholder__")?, "Value")? {
        let mod_obj = require_object(mod_raw, "Value")?;
        let mut m = PackBuildMod::default();
        load_pack_build_mod(&mut m, mod_obj)?;
        v.mods.push(m);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pack_loads_builds() {
        let obj = json!({"recommended": "1.0.0", "latest": "1.1.0", "builds": ["1.0.0", "1.1.0"]});
        let mut p = Pack::default();
        load_pack(&mut p, obj.as_object().unwrap()).unwrap();
        assert_eq!(p.recommended, "1.0.0");
        assert_eq!(p.builds, vec!["1.0.0".to_string(), "1.1.0".to_string()]);
    }

    #[test]
    fn pack_build_mod_version_is_soft() {
        let obj = json!({"minecraft": "1.7.10", "mods": [
            {"name": "m", "md5": "x", "url": "u"},
            {"name": "m2", "version": "1.2", "md5": "y", "url": "v"}
        ]});
        let mut b = PackBuild::default();
        load_pack_build(&mut b, obj.as_object().unwrap()).unwrap();
        assert_eq!(b.minecraft, "1.7.10");
        assert_eq!(b.mods[0].version, ""); // missing -> ""
        assert_eq!(b.mods[1].version, "1.2");
    }

    #[test]
    fn missing_required_field_fails() {
        let obj = json!({"recommended": "1.0.0"});
        let mut p = Pack::default();
        assert!(load_pack(&mut p, obj.as_object().unwrap()).is_err());
    }
}
