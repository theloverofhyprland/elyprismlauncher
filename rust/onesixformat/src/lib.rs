// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/minecraft/OneSixVersionFormat.cpp` — the launcher's own
//! patched version-file JSON format (`MMC-*` keys, `+libraries`, jar mods).
//!
//! Divergences:
//! - `plusJarModFromJson` generates a unique id with `QUuid::createUuid()`;
//!   the port uses a process-lifetime counter mixed with the system clock.
//! - `Java::parseJavaMeta` is folded in as [`parse_java_runtime`] with the
//!   fields the `runtimes` array carries.

use std::collections::BTreeSet;

use ely_json::{
    get_bool, get_str, get_value, require_array, require_in_object, require_integer, require_object, require_string,
    write_string, write_string_list,
};
use ely_metaformat::{parse_requires, serialize_requires, MetadataVersion, Require};
use ely_mojangformat::{read_version_properties, write_version_properties, Library, ProblemSeverity, Problems, VersionFile};
use serde_json::{json, Map, Value};

/// Mirrors `struct Agent { LibraryPtr library; QString argument; }`.
#[derive(Debug, Clone, Default)]
pub struct Agent {
    pub library: Library,
    pub argument: String,
}

/// Mirrors the `Java::Metadata` fields carried by the `runtimes` array
/// (`Java::parseJavaMeta`).
#[derive(Debug, Clone, Default)]
pub struct JavaRuntimeMeta {
    pub name: String,
    pub vendor: String,
    pub url: String,
    pub release_time: String,
    pub download_type: String,
    pub package_type: String,
    pub runtime_os: String,
    pub checksum_hash: String,
    pub checksum_type: String,
}

/// Mirrors `Java::parseJavaMeta` (the fields without the inheritable graph).
pub fn parse_java_runtime(obj: &Map<String, Value>) -> JavaRuntimeMeta {
    let mut meta = JavaRuntimeMeta {
        name: get_str(obj, "name").to_string(),
        vendor: get_str(obj, "vendor").to_string(),
        url: get_str(obj, "url").to_string(),
        release_time: get_str(obj, "releaseTime").to_string(),
        download_type: get_str(obj, "downloadType").to_string(),
        package_type: get_str(obj, "packageType").to_string(),
        runtime_os: {
            let v = get_str(obj, "runtimeOS");
            if v.is_empty() { "unknown".to_string() } else { v.to_string() }
        },
        ..Default::default()
    };
    if let Some(checksum) = get_value(obj, "checksum").as_object() {
        meta.checksum_hash = get_str(checksum, "hash").to_string();
        meta.checksum_type = get_str(checksum, "type").to_string();
    }
    meta
}

/// Mirrors the one-six library JSON: Mojang fields plus the `MMC-*` keys
/// (including the historic `MMC-absulute_url` typo, which is also read).
pub fn library_from_json(
    problems: &mut Problems,
    lib_obj: &Map<String, Value>,
    filename: &str,
) -> ely_json::Result<Library> {
    let mut out = Library::from_json(problems, lib_obj, filename)?;
    for (key, target) in [
        ("MMC-hint", 0),
        ("MMC-absulute_url", 1),
        ("MMC-absoluteUrl", 1),
        ("MMC-filename", 2),
        ("MMC-displayname", 3),
    ] {
        if let Some(v) = lib_obj.get(key).and_then(Value::as_str) {
            match target {
                0 => out.hint = v.to_string(),
                1 => out.absolute_url = v.to_string(),
                2 => out.filename_override = v.to_string(),
                _ => out.displayname = v.to_string(),
            }
        }
    }
    Ok(out)
}

/// Mirrors `OneSixVersionFormat::libraryToJson`.
pub fn library_to_json(library: &Library) -> Map<String, Value> {
    let mut lib_root = Library::to_json(library);
    if !library.absolute_url.is_empty() {
        lib_root.insert("MMC-absoluteUrl".into(), json!(library.absolute_url));
    }
    if !library.hint.is_empty() {
        lib_root.insert("MMC-hint".into(), json!(library.hint));
    }
    if !library.filename_override.is_empty() {
        lib_root.insert("MMC-filename".into(), json!(library.filename_override));
    }
    if !library.displayname.is_empty() {
        lib_root.insert("MMC-displayname".into(), json!(library.displayname));
    }
    lib_root
}

/// Mirrors the anchored uid regex `[a-zA-Z0-9-_]+(?:\.[a-zA-Z0-9-_]+)*`.
fn uid_is_valid(uid: &str) -> bool {
    if uid.is_empty() {
        return false;
    }
    uid.split('.').all(|part| {
        !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

fn plus_jar_mod_unique_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    // stand-in for QUuid::createUuid(): unique enough for a jar-mod id
    format!("{:x}{:x}", t, n)
}

/// Mirrors `OneSixVersionFormat::plusJarModFromJson` — makes up a unique
/// library name and keeps the original file name as the display name.
pub fn plus_jar_mod_from_json(
    lib_obj: &Map<String, Value>,
    filename: &str,
    original_name: &str,
) -> ely_json::Result<Library> {
    if !lib_obj.contains_key("name") {
        return Err(ely_json::JsonError(format!(
            "{filename}contains a jarmod that doesn't have a 'name' field"
        )));
    }
    let mut out = Library::default();
    out.name = ely_gradlespecifier::GradleSpecifier::parse(&format!(
        "org.multimc.jarmods:{}:1",
        plus_jar_mod_unique_id()
    ));
    // filename override is the old name
    out.filename_override = get_str(lib_obj, "name").to_string();
    // it needs to be local, it is stored in the instance jarmods folder
    out.hint = "local".to_string();

    // read the original name if present - some versions did not set it
    let display_name = get_str(lib_obj, "originalName");
    if display_name.is_empty() {
        out.displayname = original_name.replace(" (jar mod)", "");
    } else {
        out.displayname = display_name.to_string();
    }
    Ok(out)
}

/// The extra fields the OneSix format carries on top of the Mojang
/// properties (mirrors the `VersionFile` members).
#[derive(Debug, Clone, Default)]
pub struct OneSixExtras {
    pub order: Option<i64>,
    pub applet_class: String,
    pub add_tweakers: Vec<String>,
    pub traits: BTreeSet<String>,
    pub addn_jvm_arguments: Vec<String>,
    pub jar_mods: Vec<Library>,
    pub mods: Vec<Library>,
    pub maven_files: Vec<Library>,
    pub agents: Vec<Agent>,
    pub main_jar: Option<Library>,
    pub requires: Vec<Require>,
    pub conflicts: Vec<Require>,
    pub volatile: bool,
    pub runtimes: Vec<JavaRuntimeMeta>,
}

/// Mirrors `OneSixVersionFormat::versionFileFromJson(doc, filename, requireOrder)`.
///
/// Returns the version file (the mojangformat one, with extras attached via
/// the returned struct) — the C++ merges into one object.
pub fn version_file_from_json(
    doc: &Value,
    filename: &str,
    require_order: bool,
) -> ely_json::Result<(VersionFile, OneSixExtras)> {
    if doc.is_null() {
        return Err(ely_json::JsonError(format!("{filename} is empty or null")));
    }
    let root = require_object(doc, filename)?;
    let mut out = VersionFile::default();
    let mut extras = OneSixExtras::default();

    match MetadataVersion::InitialRelease {
        _ => {
            // Meta::parseFormatVersion(root, false)
            let format_version = ely_metaformat::parse_format_version(root, false);
            if format_version == MetadataVersion::Invalid {
                return Err(ely_json::JsonError(format!(
                    "{filename} does not contain a recognizable version of the metadata format."
                )));
            }
        }
    }

    if require_order {
        if root.contains_key("order") {
            extras.order = Some(require_integer(get_value(root, "order"), "Value")?);
        } else {
            // FIXME (as in C++): only logged
        }
    }

    out.name = get_str(root, "name").to_string();
    out.uid = if root.contains_key("uid") {
        get_str(root, "uid").to_string()
    } else {
        get_str(root, "fileId").to_string()
    };
    if !uid_is_valid(&out.uid) {
        // qCritical: illegal characters!
        out.add_problem(
            ProblemSeverity::Error,
            "The component's 'uid' contains illegal characters! This can cause security issues.".into(),
        );
    }

    out.version = get_str(root, "version").to_string();

    read_version_properties(root, &mut out)?;

    // added for legacy Minecraft window embedding, TODO: remove
    extras.applet_class = get_str(root, "appletClass").to_string();

    if let Some(tweakers) = root.get("+tweakers") {
        for tweaker in require_array(tweakers, "Value")? {
            extras.add_tweakers.push(require_string(tweaker, "Value")?.to_string());
        }
    }
    if let Some(traits) = root.get("+traits") {
        for trait_val in require_array(traits, "Value")? {
            extras.traits.insert(require_string(trait_val, "Value")?.to_string());
        }
    }
    if let Some(args) = root.get("+jvmArgs") {
        for arg in require_array(args, "Value")? {
            extras.addn_jvm_arguments.push(require_string(arg, "Value")?.to_string());
        }
    }

    if let Some(jar_mods) = root.get("jarMods") {
        for lib_val in require_array(jar_mods, "Value")? {
            let lib_obj = require_object(lib_val, "Value")?;
            // jarModFromJson == libraryFromJson
            extras.jar_mods.push(library_from_json(&mut out.problems, lib_obj, filename)?);
        }
    } else if let Some(jar_mods) = root.get("+jarMods") {
        // DEPRECATED: old style '+jarMods' are only here for backwards compat
        for lib_val in require_array(jar_mods, "Value")? {
            let lib_obj = require_object(lib_val, "Value")?;
            extras.jar_mods.push(plus_jar_mod_from_json(lib_obj, filename, &out.name)?);
        }
    }

    if let Some(mods) = root.get("mods") {
        for lib_val in require_array(mods, "Value")? {
            let lib_obj = require_object(lib_val, "Value")?;
            extras.mods.push(library_from_json(&mut out.problems, lib_obj, filename)?);
        }
    }

    let read_libs = |which: &str, out_list: &mut Vec<Library>, problems: &mut Problems| -> ely_json::Result<()> {
        for lib_val in require_array(get_value(root, which), "Value")? {
            let lib_obj = require_object(lib_val, "Value")?;
            out_list.push(library_from_json(problems, lib_obj, filename)?);
        }
        Ok(())
    };
    let has_plus_libs = root.contains_key("+libraries");
    let has_libs = root.contains_key("libraries");
    if has_plus_libs && has_libs {
        out.add_problem(
            ProblemSeverity::Warning,
            "Version file has both '+libraries' and 'libraries'. This is no longer supported.".into(),
        );
        read_libs("libraries", &mut out.libraries, &mut out.problems)?;
        read_libs("+libraries", &mut out.libraries, &mut out.problems)?;
    } else if has_libs {
        read_libs("libraries", &mut out.libraries, &mut out.problems)?;
    } else if has_plus_libs {
        read_libs("+libraries", &mut out.libraries, &mut out.problems)?;
    }

    if let Some(maven_files) = root.get("mavenFiles") {
        read_libs("mavenFiles", &mut extras.maven_files, &mut out.problems)
            .map_err(|_| ely_json::JsonError("mavenFiles".into()))?;
    }

    if let Some(agents) = root.get("+agents") {
        for agent_val in require_array(agents, "Value")? {
            let agent_obj = require_object(agent_val, "Value")?;
            let lib = library_from_json(&mut out.problems, agent_obj, filename)?;
            let argument = get_str(agent_obj, "argument").to_string();
            extras.agents.push(Agent { library: lib, argument });
        }
    }

    // if we have mainJar, just use it
    if let Some(main_jar) = root.get("mainJar") {
        extras.main_jar = Some(library_from_json(&mut out.problems, require_object(main_jar, "Value")?, filename)?);
    }
    // else reconstruct it from downloads and id ... if that's available
    else if !out.minecraft_version.is_empty() {
        let mut lib = Library::default();
        lib.name = ely_gradlespecifier::GradleSpecifier::parse(&format!(
            "com.mojang:minecraft:{}:client",
            out.minecraft_version
        ));
        if let Some(client) = out.mojang_downloads.get("client") {
            lib.mojang_downloads = Some(ely_mojangformat::MojangLibraryDownloadInfo {
                artifact: Some(client.clone()),
                ..Default::default()
            });
        } else {
            out.add_problem(
                ProblemSeverity::Error,
                "URL for the main jar could not be determined - Mojang removed the server that we used as fallback."
                    .into(),
            );
        }
        extras.main_jar = Some(lib);
    }

    if root.contains_key("requires") {
        extras.requires = parse_requires(root, "requires")?;
    }
    let depends_on_mc = get_str(root, "mcVersion");
    if !depends_on_mc.is_empty() {
        let mc_req = Require {
            uid: "net.minecraft".into(),
            equals_version: depends_on_mc.to_string(),
            suggests: String::new(),
        };
        if !extras.requires.iter().any(|r| r.uid == mc_req.uid) {
            extras.requires.push(mc_req);
        }
    }
    if root.contains_key("conflicts") {
        extras.conflicts = parse_requires(root, "conflicts")?;
    }
    if root.contains_key("volatile") {
        extras.volatile = get_bool(root, "volatile");
    }

    if let Some(runtimes) = get_value(root, "runtimes").as_array() {
        for runtime in runtimes {
            extras.runtimes.push(parse_java_runtime(require_object(runtime, "Value")?));
        }
    }

    // removed features that shouldn't be used
    for (key, name) in [
        ("tweakers", "tweakers"),
        ("-libraries", "-libraries"),
        ("-tweakers", "-tweakers"),
        ("-minecraftArguments", "-minecraftArguments"),
        ("+minecraftArguments", "+minecraftArguments"),
    ] {
        if root.contains_key(key) {
            out.add_problem(ProblemSeverity::Error, format!("Version file contains unsupported element '{name}'"));
        }
    }
    Ok((out, extras))
}

/// Mirrors `OneSixVersionFormat::versionFileToJson`.
pub fn version_file_to_json(
    patch: &VersionFile,
    extras: &OneSixExtras,
) -> Map<String, Value> {
    let mut root = Map::new();
    write_string(&mut root, "name", &patch.name);
    write_string(&mut root, "uid", &patch.uid);
    write_string(&mut root, "version", &patch.version);
    ely_metaformat::serialize_format_version(&mut root, MetadataVersion::InitialRelease);
    write_version_properties(patch, &mut root);

    if let Some(main_jar) = &extras.main_jar {
        root.insert("mainJar".into(), Value::Object(library_to_json(main_jar)));
    }
    write_string(&mut root, "appletClass", &extras.applet_class);
    write_string_list(&mut root, "+tweakers", &extras.add_tweakers);
    write_string_list(&mut root, "+traits", &extras.traits.iter().cloned().collect::<Vec<_>>());
    write_string_list(&mut root, "+jvmArgs", &extras.addn_jvm_arguments);
    if !extras.agents.is_empty() {
        let array: Vec<Value> = extras
            .agents
            .iter()
            .map(|value| {
                let mut agent_out = library_to_json(&value.library);
                if !value.argument.is_empty() {
                    agent_out.insert("argument".into(), json!(value.argument));
                }
                Value::Object(agent_out)
            })
            .collect();
        root.insert("+agents".into(), Value::Array(array));
    }
    if !patch.libraries.is_empty() {
        let array: Vec<Value> = patch.libraries.iter().map(|l| Value::Object(library_to_json(l))).collect();
        root.insert("libraries".into(), Value::Array(array));
    }
    if !extras.maven_files.is_empty() {
        let array: Vec<Value> = extras.maven_files.iter().map(|l| Value::Object(library_to_json(l))).collect();
        root.insert("mavenFiles".into(), Value::Array(array));
    }
    if !extras.jar_mods.is_empty() {
        let array: Vec<Value> = extras.jar_mods.iter().map(|l| Value::Object(library_to_json(l))).collect();
        root.insert("jarMods".into(), Value::Array(array));
    }
    if !extras.mods.is_empty() {
        // C++ quirk kept: writes jarMods entries under "mods"
        let array: Vec<Value> = extras.jar_mods.iter().map(|l| Value::Object(library_to_json(l))).collect();
        root.insert("mods".into(), Value::Array(array));
    }
    if !extras.requires.is_empty() {
        serialize_requires(&mut root, &extras.requires, "requires");
    }
    if !extras.conflicts.is_empty() {
        serialize_requires(&mut root, &extras.conflicts, "conflicts");
    }
    if extras.volatile {
        root.insert("volatile".into(), json!(true));
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn library_mmc_keys_roundtrip() {
        let lib = obj(json!({
            "name": "a.b:c:1.0",
            "MMC-hint": "local",
            "MMC-absulute_url": "https://typo",
            "MMC-filename": "f.jar",
            "MMC-displayname": "Display"
        }));
        let l = library_from_json(&mut Vec::new(), &lib, "f.json").unwrap();
        assert_eq!(l.hint, "local");
        assert_eq!(l.absolute_url, "https://typo"); // the typo key wins first
        assert_eq!(l.filename_override, "f.jar");
        assert_eq!(l.displayname, "Display");

        let written = library_to_json(&l);
        assert_eq!(written["MMC-hint"], json!("local"));
        assert_eq!(written["MMC-absoluteUrl"], json!("https://typo"));
        // the typo key is only read, never written
        assert!(written.get("MMC-absulute_url").is_none());
    }

    #[test]
    fn uid_validation() {
        assert!(uid_is_valid("net.minecraft"));
        assert!(uid_is_valid("org.lwjgl3"));
        assert!(!uid_is_valid("bad uid!"));
        assert!(!uid_is_valid(".leading.dot"));
        assert!(!uid_is_valid(""));
    }

    #[test]
    fn full_version_roundtrip() {
        let doc = json!({
            "formatVersion": 1,
            "name": "Fabric Loader",
            "uid": "net.fabricmc.fabric-loader",
            "version": "0.14.21",
            "order": 10,
            "+tweakers": ["mod.arch.Class"],
            "+traits": ["oldsnapshots"],
            "+jvmArgs": ["-Dfoo=bar"],
            "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
            "libraries": [{"name": "a.b:c:1.0"}],
            "+libraries": [{"name": "d.e:f:2.0", "MMC-hint": "local"}],
            "mcVersion": "1.20.1",
            "volatile": true
        });
        let (vf, extras) = version_file_from_json(&doc, "f.json", true).unwrap();
        assert_eq!(extras.order, Some(10));
        assert_eq!(extras.add_tweakers, vec!["mod.arch.Class"]);
        assert!(extras.traits.contains("oldsnapshots"));
        assert_eq!(extras.addn_jvm_arguments, vec!["-Dfoo=bar"]);
        // both 'libraries' and '+libraries' present -> both read + a warning
        assert_eq!(vf.libraries.len(), 2);
        assert_eq!(extras.requires.len(), 1);
        assert_eq!(extras.requires[0].uid, "net.minecraft");
        assert_eq!(extras.requires[0].equals_version, "1.20.1");
        assert!(extras.volatile);
        assert_eq!(vf.problems.len(), 1);
        assert_eq!(vf.problems[0].0, ProblemSeverity::Warning);

        let written = version_file_to_json(&vf, &extras);
        assert_eq!(written["formatVersion"], json!(1));
        // C++ quirk: versionFileToJson does NOT serialize 'order'
        assert!(written.get("order").is_none());
        assert_eq!(written["+traits"], json!(["oldsnapshots"]));
        assert_eq!(written["volatile"], json!(true));
        assert_eq!(written["requires"][0]["uid"], json!("net.minecraft"));
        assert_eq!(written["libraries"][0]["name"], json!("a.b:c:1.0"));
    }

    #[test]
    fn both_libraries_keys_is_a_warning() {
        let doc = json!({
            "formatVersion": 1,
            "name": "x", "uid": "x.y", "version": "1",
            "libraries": [{"name": "a.b:c:1.0"}],
            "+libraries": [{"name": "d.e:f:2.0"}]
        });
        let (vf, _) = version_file_from_json(&doc, "f.json", false).unwrap();
        assert_eq!(vf.problems.len(), 1);
        assert_eq!(vf.problems[0].0, ProblemSeverity::Warning);
        assert_eq!(vf.libraries.len(), 2);
    }

    #[test]
    fn main_jar_reconstruction() {
        // explicit mainJar
        let with_jar = json!({
            "formatVersion": 1, "name": "x", "uid": "x.y", "version": "1",
            "mainJar": {"name": "com.mojang:minecraft:1.20.1:client"}
        });
        let (_, extras) = version_file_from_json(&with_jar, "f.json", false).unwrap();
        assert!(extras.main_jar.is_some());

        // reconstructed from mojangDownloads.client
        let reconstructed = json!({
            "formatVersion": 1, "name": "x", "uid": "x.y", "version": "1",
            "id": "1.20.1",
            "downloads": {"client": {"sha1": "h", "url": "https://piston", "size": 1}}
        });
        let (vf, extras) = version_file_from_json(&reconstructed, "f.json", false).unwrap();
        let main_jar = extras.main_jar.unwrap();
        assert_eq!(main_jar.name.serialize(), "com.mojang:minecraft:1.20.1:client");
        assert_eq!(
            main_jar.mojang_downloads.unwrap().artifact.unwrap().url,
            "https://piston"
        );

        // no downloads -> error problem, but still a mainJar stub
        let bare = json!({"formatVersion": 1, "name": "x", "uid": "x.y", "version": "1", "id": "1.20.1"});
        let (vf, extras) = version_file_from_json(&bare, "f.json", false).unwrap();
        assert!(extras.main_jar.is_some());
        assert!(vf.problems.iter().any(|(s, m)| *s == ProblemSeverity::Error && m.contains("main jar")));
    }

    #[test]
    fn plus_jar_mod_makes_up_a_name() {
        let jm = obj(json!({"name": "mod.jar"}));
        let l = plus_jar_mod_from_json(&jm, "f.json", "OptiFine (jar mod)").unwrap();
        assert!(l.name.serialize().starts_with("org.multimc.jarmods:"));
        assert!(l.name.is_valid());
        assert_eq!(l.hint, "local");
        assert_eq!(l.filename_override, "mod.jar");
        assert_eq!(l.displayname, "OptiFine"); // " (jar mod)" stripped

        // originalName wins when present
        let jm2 = obj(json!({"name": "mod.jar", "originalName": "orig.jar"}));
        assert_eq!(plus_jar_mod_from_json(&jm2, "f.json", "X").unwrap().displayname, "orig.jar");
    }

    #[test]
    fn unsupported_elements_are_errors() {
        let doc = json!({
            "formatVersion": 1, "name": "x", "uid": "x.y", "version": "1",
            "tweakers": [], "-libraries": []
        });
        let (vf, _) = version_file_from_json(&doc, "f.json", false).unwrap();
        assert_eq!(vf.problems.len(), 2);
        assert!(vf.problems.iter().all(|(s, _)| *s == ProblemSeverity::Error));
    }

    #[test]
    fn missing_uid_uses_file_id() {
        let doc = json!({"formatVersion": 1, "fileId": "x.y", "name": "x", "version": "1"});
        let (vf, _) = version_file_from_json(&doc, "f.json", false).unwrap();
        assert_eq!(vf.uid, "x.y");
    }
}
