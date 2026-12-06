//! Builds a Minecraft command line from existing PrismLauncher instance data
//! and starts the game with an Ely.by session.
//!
//! Nothing here downloads game files. The instance must already have been
//! prepared by PrismLauncher, which keeps this stage fast and side-effect free.

use crate::authlib;
use crate::ely_auth::ElySession;
use crate::prism_data::{Instance, read_key_value_file};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use zip::ZipArchive;

const MINECRAFT_UID: &str = "net.minecraft";

#[derive(Debug, Clone)]
pub struct LaunchRequest {
    pub root: PathBuf,
    pub instance: Instance,
    pub session: ElySession,
}

#[derive(Debug, Deserialize, Default)]
struct PackFile {
    #[serde(default)]
    components: Vec<PackComponent>,
}

#[derive(Debug, Deserialize, Default)]
struct PackComponent {
    #[serde(default)]
    uid: String,
    #[serde(default)]
    version: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct VersionPatch {
    #[serde(default, rename = "mainClass")]
    main_class: Option<String>,
    #[serde(default)]
    libraries: Vec<Library>,
    #[serde(default)]
    arguments: Option<Arguments>,
    #[serde(default, rename = "minecraftArguments")]
    minecraft_arguments: Option<String>,
    #[serde(default, rename = "assetIndex")]
    asset_index: Option<AssetIndex>,
}

#[derive(Debug, Deserialize, Default)]
struct Arguments {
    #[serde(default)]
    game: Vec<Argument>,
    #[serde(default)]
    jvm: Vec<Argument>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Argument {
    Plain(String),
    Ruled {
        rules: Option<Vec<Rule>>,
        value: ArgumentValue,
    },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ArgumentValue {
    One(String),
    Many(Vec<String>),
}

#[derive(Debug, Deserialize, Default)]
struct Library {
    #[serde(default)]
    name: String,
    #[serde(default)]
    downloads: Option<LibraryDownloads>,
    #[serde(default)]
    natives: BTreeMap<String, String>,
    #[serde(default)]
    rules: Option<Vec<Rule>>,
}

#[derive(Debug, Deserialize, Default)]
struct LibraryDownloads {
    #[serde(default)]
    artifact: Option<Artifact>,
    #[serde(default)]
    classifiers: BTreeMap<String, Artifact>,
}

#[derive(Debug, Deserialize, Default, Clone)]
struct Artifact {
    #[serde(default)]
    path: String,
}

#[derive(Debug, Deserialize)]
struct AssetIndex {
    #[serde(default)]
    id: String,
}

#[derive(Debug, Deserialize)]
struct Rule {
    #[serde(default)]
    action: String,
    #[serde(default)]
    os: Option<RuleOs>,
}

#[derive(Debug, Deserialize)]
struct RuleOs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    arch: Option<String>,
}

#[derive(Debug)]
struct LaunchPlan {
    java: PathBuf,
    work_dir: PathBuf,
    args: Vec<String>,
}

/// Starts Minecraft and returns the process id. The child is deliberately
/// detached: closing the launcher must not kill a running game.
pub fn launch(request: LaunchRequest) -> Result<u32> {
    let plan = build_plan(&request)?;
    let child = Command::new(&plan.java)
        .args(&plan.args)
        .current_dir(&plan.work_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("failed to start {}", plan.java.display()))?;
    Ok(child.id())
}

fn build_plan(request: &LaunchRequest) -> Result<LaunchPlan> {
    let instance_dir = request.instance.path.as_path();
    let cfg = read_key_value_file(&instance_dir.join("instance.cfg")).unwrap_or_default();
    let patches = load_patches(&request.root, instance_dir)?;
    if patches.is_empty() {
        bail!(
            "no version metadata for {}; open the instance once in PrismLauncher first",
            request.instance.name
        );
    }

    let main_class = patches
        .iter()
        .rev()
        .find_map(|patch| patch.main_class.clone())
        .context("version metadata has no mainClass")?;

    let minecraft_version = request
        .instance
        .minecraft_version
        .clone()
        .or_else(|| pack_minecraft_version(instance_dir))
        .context("could not determine the Minecraft version of this instance")?;

    let work_dir = game_directory(instance_dir);
    fs::create_dir_all(&work_dir)
        .with_context(|| format!("failed to create {}", work_dir.display()))?;

    let natives_dir = instance_dir.join("natives");
    fs::create_dir_all(&natives_dir)
        .with_context(|| format!("failed to create {}", natives_dir.display()))?;

    let classpath = collect_classpath(&request.root, instance_dir, &patches, &natives_dir)?;
    if classpath.is_empty() {
        bail!(
            "no local libraries found for {}; launch it once in PrismLauncher to download them",
            request.instance.name
        );
    }

    let asset_index = patches
        .iter()
        .rev()
        .find_map(|patch| patch.asset_index.as_ref().map(|index| index.id.clone()))
        .unwrap_or_else(|| minecraft_version.clone());

    let vars = launch_variables(
        request,
        &classpath,
        &natives_dir,
        &work_dir,
        &minecraft_version,
        &asset_index,
    )?;

    let patch_jvm_args = argument_list(&patches, true, &vars);
    let mut args = Vec::new();
    args.push(format!("-Xmx{}m", max_memory(&cfg)));
    // Only add our own classpath/library flags when the metadata does not
    // already provide them, otherwise Java sees two conflicting -cp values.
    if !patch_jvm_args
        .iter()
        .any(|arg| arg == "-cp" || arg == "-classpath")
    {
        args.push("-cp".into());
        args.push(join_paths(&classpath)?);
    }
    if !patch_jvm_args
        .iter()
        .any(|arg| arg.starts_with("-Djava.library.path="))
    {
        args.push(format!("-Djava.library.path={}", natives_dir.display()));
    }
    args.extend(authlib::jvm_arguments(&request.root)?);
    args.extend(patch_jvm_args);
    args.push(main_class);

    let game_args = argument_list(&patches, false, &vars);
    if game_args.is_empty() {
        args.extend(legacy_game_args(&patches, &vars));
    } else {
        args.extend(game_args);
    }

    Ok(LaunchPlan {
        java: java_path(&cfg),
        work_dir,
        args,
    })
}

fn launch_variables(
    request: &LaunchRequest,
    classpath: &[PathBuf],
    natives_dir: &Path,
    work_dir: &Path,
    minecraft_version: &str,
    asset_index: &str,
) -> Result<BTreeMap<String, String>> {
    let assets_root = request.root.join("assets");
    let profile = &request.session.selected_profile;

    let mut vars = BTreeMap::new();
    vars.insert(
        "auth_access_token".into(),
        request.session.access_token.clone(),
    );
    vars.insert("auth_session".into(), request.session.access_token.clone());
    vars.insert("auth_player_name".into(), profile.name.clone());
    vars.insert("auth_uuid".into(), profile.id.clone());
    vars.insert("clientid".into(), request.session.client_token.clone());
    vars.insert("classpath".into(), join_paths(classpath)?);
    vars.insert("assets_root".into(), path_string(&assets_root));
    vars.insert(
        "game_assets".into(),
        path_string(&assets_root.join("virtual/legacy")),
    );
    vars.insert("assets_index_name".into(), asset_index.to_string());
    vars.insert("game_directory".into(), path_string(work_dir));
    vars.insert("natives_directory".into(), path_string(natives_dir));
    vars.insert("launcher_name".into(), "ElyPrismLauncher".into());
    vars.insert("launcher_version".into(), env!("CARGO_PKG_VERSION").into());
    vars.insert("user_properties".into(), "{}".into());
    vars.insert("user_type".into(), "mojang".into());
    vars.insert("version_name".into(), minecraft_version.to_string());
    vars.insert("version_type".into(), "release".into());
    Ok(vars)
}

/// Prism keeps the game files in `minecraft/`, MultiMC-era instances use
/// `.minecraft/`. Honour whichever already exists.
fn game_directory(instance_dir: &Path) -> PathBuf {
    let dot = instance_dir.join(".minecraft");
    if dot.is_dir() {
        return dot;
    }
    instance_dir.join("minecraft")
}

fn load_patches(root: &Path, instance_dir: &Path) -> Result<Vec<VersionPatch>> {
    let pack_path = instance_dir.join("mmc-pack.json");
    let bytes =
        fs::read(&pack_path).with_context(|| format!("failed to read {}", pack_path.display()))?;
    let pack: PackFile = serde_json::from_slice(&bytes)
        .with_context(|| format!("failed to parse {}", pack_path.display()))?;

    let mut patches = Vec::new();
    for component in pack.components {
        if let Some(patch) = read_patch(root, instance_dir, &component)? {
            patches.push(patch);
        }
    }
    Ok(patches)
}

fn read_patch(
    root: &Path,
    instance_dir: &Path,
    component: &PackComponent,
) -> Result<Option<VersionPatch>> {
    let file = format!("{}.json", component.uid);
    let mut candidates = vec![instance_dir.join("patches").join(&file)];
    if let Some(version) = &component.version {
        candidates.push(
            root.join("meta")
                .join(&component.uid)
                .join(format!("{version}.json")),
        );
    }

    for path in candidates {
        if !path.exists() {
            continue;
        }
        let bytes =
            fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
        let patch = serde_json::from_slice(&bytes)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        return Ok(Some(patch));
    }
    Ok(None)
}

fn collect_classpath(
    root: &Path,
    instance_dir: &Path,
    patches: &[VersionPatch],
    natives_dir: &Path,
) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    for patch in patches {
        for library in &patch.libraries {
            if !rules_allow(library.rules.as_deref()) {
                continue;
            }

            let relative = library
                .downloads
                .as_ref()
                .and_then(|downloads| downloads.artifact.as_ref())
                .map(|artifact| artifact.path.clone())
                .filter(|path| !path.is_empty())
                .or_else(|| maven_path(&library.name));
            if let Some(relative) = relative {
                add_library(root, instance_dir, &relative, &mut seen, &mut out);
            }

            extract_library_natives(root, instance_dir, library, natives_dir)?;
        }
    }
    Ok(out)
}

fn extract_library_natives(
    root: &Path,
    instance_dir: &Path,
    library: &Library,
    natives_dir: &Path,
) -> Result<()> {
    let Some(classifier) = library
        .natives
        .get(os_name())
        .map(|value| value.replace("${arch}", arch_bits()))
    else {
        return Ok(());
    };
    let Some(artifact) = library
        .downloads
        .as_ref()
        .and_then(|downloads| downloads.classifiers.get(&classifier))
    else {
        return Ok(());
    };

    for base in [root, instance_dir] {
        let jar = base.join("libraries").join(&artifact.path);
        if jar.exists() {
            return extract_natives(&jar, natives_dir)
                .with_context(|| format!("failed to unpack natives from {}", jar.display()));
        }
    }
    Ok(())
}

fn add_library(
    root: &Path,
    instance_dir: &Path,
    relative: &str,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
) {
    for base in [root, instance_dir] {
        let path = base.join("libraries").join(relative);
        if path.exists() && seen.insert(path.clone()) {
            out.push(path);
            return;
        }
    }
}

fn extract_natives(jar: &Path, out_dir: &Path) -> Result<()> {
    let file = fs::File::open(jar)?;
    let mut zip = ZipArchive::new(file)?;

    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        if entry.is_dir() || entry.name().starts_with("META-INF/") {
            continue;
        }
        // Flatten and take only the file name: zip entries are untrusted input
        // and `../` paths must never escape the natives directory.
        let Some(name) = entry.enclosed_name().and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_string())
        }) else {
            continue;
        };
        let mut target = fs::File::create(out_dir.join(name))?;
        std::io::copy(&mut entry, &mut target)?;
    }
    Ok(())
}

fn argument_list(
    patches: &[VersionPatch],
    jvm: bool,
    vars: &BTreeMap<String, String>,
) -> Vec<String> {
    patches
        .iter()
        .filter_map(|patch| patch.arguments.as_ref())
        .flat_map(|arguments| {
            if jvm {
                arguments.jvm.iter()
            } else {
                arguments.game.iter()
            }
        })
        .filter(|argument| argument_allowed(argument))
        .flat_map(argument_values)
        .map(|value| substitute(value, vars))
        .collect()
}

fn legacy_game_args(patches: &[VersionPatch], vars: &BTreeMap<String, String>) -> Vec<String> {
    patches
        .iter()
        .rev()
        .find_map(|patch| patch.minecraft_arguments.as_ref())
        .map(|arguments| {
            arguments
                .split_whitespace()
                .map(|value| substitute(value, vars))
                .collect()
        })
        .unwrap_or_default()
}

fn argument_allowed(argument: &Argument) -> bool {
    match argument {
        Argument::Plain(_) => true,
        Argument::Ruled { rules, .. } => rules_allow(rules.as_deref()),
    }
}

fn argument_values(argument: &Argument) -> Vec<&str> {
    match argument {
        Argument::Plain(value) => vec![value.as_str()],
        Argument::Ruled { value, .. } => match value {
            ArgumentValue::One(value) => vec![value.as_str()],
            ArgumentValue::Many(values) => values.iter().map(String::as_str).collect(),
        },
    }
}

/// Mojang rule semantics: the last matching rule wins, and an empty rule list
/// means "allow".
fn rules_allow(rules: Option<&[Rule]>) -> bool {
    let Some(rules) = rules else { return true };
    if rules.is_empty() {
        return true;
    }

    let mut allowed = false;
    for rule in rules {
        if os_matches(rule.os.as_ref()) {
            allowed = rule.action == "allow";
        }
    }
    allowed
}

fn os_matches(os: Option<&RuleOs>) -> bool {
    let Some(os) = os else { return true };

    if let Some(name) = &os.name
        && name != os_name()
    {
        return false;
    }
    if let Some(arch) = &os.arch
        && !arch_matches(arch)
    {
        return false;
    }
    true
}

fn arch_matches(arch: &str) -> bool {
    match arch {
        "x86" => std::env::consts::ARCH == "x86",
        "x86_64" | "amd64" => std::env::consts::ARCH == "x86_64",
        "arm64" | "aarch64" => std::env::consts::ARCH == "aarch64",
        other => other == std::env::consts::ARCH,
    }
}

/// Prism only applies the per-instance memory setting when the instance
/// overrides the global one.
fn max_memory(cfg: &BTreeMap<String, String>) -> u32 {
    let overridden = cfg
        .get("OverrideMemory")
        .map(|value| value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if !overridden {
        return 2048;
    }
    cfg.get("MaxMemAlloc")
        .and_then(|value| value.parse().ok())
        .filter(|value| *value >= 512)
        .unwrap_or(2048)
}

fn java_path(cfg: &BTreeMap<String, String>) -> PathBuf {
    let overridden = cfg
        .get("OverrideJavaLocation")
        .map(|value| value.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    if overridden && let Some(path) = cfg.get("JavaPath").filter(|value| !value.is_empty()) {
        return PathBuf::from(path);
    }
    PathBuf::from("java")
}

fn join_paths(paths: &[PathBuf]) -> Result<String> {
    let joined = std::env::join_paths(paths).context("failed to build the Java classpath")?;
    Ok(joined.to_string_lossy().to_string())
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().to_string()
}

fn substitute(value: &str, vars: &BTreeMap<String, String>) -> String {
    if !value.contains("${") {
        return value.to_string();
    }
    let mut out = value.to_string();
    for (key, replacement) in vars {
        out = out.replace(&format!("${{{key}}}"), replacement);
    }
    out
}

/// `group:artifact:version[:classifier]` to a Maven repository path.
fn maven_path(name: &str) -> Option<String> {
    let mut parts = name.split(':');
    let group = parts.next()?.replace('.', "/");
    let artifact = parts.next()?;
    let version = parts.next()?;
    if group.is_empty() || artifact.is_empty() || version.is_empty() {
        return None;
    }

    let classifier = parts
        .next()
        .map(|value| format!("-{value}"))
        .unwrap_or_default();
    Some(format!(
        "{group}/{artifact}/{version}/{artifact}-{version}{classifier}.jar"
    ))
}

fn pack_minecraft_version(instance_dir: &Path) -> Option<String> {
    let bytes = fs::read(instance_dir.join("mmc-pack.json")).ok()?;
    let pack: PackFile = serde_json::from_slice(&bytes).ok()?;
    pack.components
        .into_iter()
        .find(|component| component.uid == MINECRAFT_UID)
        .and_then(|component| component.version)
}

fn os_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "osx",
        other => other,
    }
}

fn arch_bits() -> &'static str {
    if cfg!(target_pointer_width = "64") {
        "64"
    } else {
        "32"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_maven_coordinates() {
        assert_eq!(
            maven_path("org.lwjgl:lwjgl:3.3.3").unwrap(),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"
        );
        assert_eq!(
            maven_path("org.lwjgl:lwjgl:3.3.3:natives-windows").unwrap(),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"
        );
        assert!(maven_path("broken").is_none());
    }

    #[test]
    fn substitutes_known_variables_only() {
        let vars = BTreeMap::from([("auth_player_name".to_string(), "Alex".to_string())]);
        assert_eq!(substitute("${auth_player_name}", &vars), "Alex");
        assert_eq!(substitute("--demo", &vars), "--demo");
        assert_eq!(substitute("${unknown}", &vars), "${unknown}");
    }

    #[test]
    fn empty_or_missing_rules_allow_the_entry() {
        assert!(rules_allow(None));
        assert!(rules_allow(Some(&[])));
    }

    #[test]
    fn disallow_rule_for_the_current_os_wins() {
        let rules = vec![
            Rule {
                action: "allow".into(),
                os: None,
            },
            Rule {
                action: "disallow".into(),
                os: Some(RuleOs {
                    name: Some(os_name().to_string()),
                    arch: None,
                }),
            },
        ];
        assert!(!rules_allow(Some(&rules)));
    }

    #[test]
    fn memory_is_only_taken_from_overriding_instances() {
        let mut cfg = BTreeMap::new();
        cfg.insert("MaxMemAlloc".to_string(), "8192".to_string());
        assert_eq!(max_memory(&cfg), 2048);

        cfg.insert("OverrideMemory".to_string(), "true".to_string());
        assert_eq!(max_memory(&cfg), 8192);

        cfg.insert("MaxMemAlloc".to_string(), "16".to_string());
        assert_eq!(max_memory(&cfg), 2048);
    }

    #[test]
    fn game_arguments_carry_the_ely_session() {
        let vars = BTreeMap::from([
            ("auth_access_token".to_string(), "token".to_string()),
            ("auth_player_name".to_string(), "Alex".to_string()),
        ]);
        let patch = VersionPatch {
            minecraft_arguments: Some(
                "--username ${auth_player_name} --accessToken ${auth_access_token}".into(),
            ),
            ..VersionPatch::default()
        };
        let args = legacy_game_args(std::slice::from_ref(&patch), &vars);
        assert_eq!(args, vec!["--username", "Alex", "--accessToken", "token"]);
    }
}
