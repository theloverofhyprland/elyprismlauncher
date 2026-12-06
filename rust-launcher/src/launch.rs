use crate::authlib;
use crate::ely_auth::ElySession;
use crate::prism_data::Instance;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use zip::ZipArchive;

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
    Ruled { rules: Option<Vec<Rule>>, value: ArgumentValue },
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
    id: String,
}

#[derive(Debug, Deserialize)]
struct Rule {
    action: String,
    os: Option<RuleOs>,
}

#[derive(Debug, Deserialize)]
struct RuleOs {
    name: Option<String>,
    arch: Option<String>,
}

#[derive(Debug)]
struct LaunchPlan {
    java: PathBuf,
    work_dir: PathBuf,
    args: Vec<String>,
}

pub fn launch(request: LaunchRequest) -> Result<u32> {
    let plan = build_plan(&request)?;
    let mut child = Command::new(&plan.java)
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
    let cfg = read_key_value_file(&request.instance.path.join("instance.cfg")).unwrap_or_default();
    let patches = load_patches(&request.root, &request.instance.path)?;
    if patches.is_empty() {
        bail!("{} has no readable mmc-pack.json patches", request.instance.name);
    }

    let main_class = patches
        .iter()
        .rev()
        .find_map(|patch| patch.main_class.clone())
        .context("could not find Minecraft mainClass in version metadata")?;

    let minecraft_version = request
        .instance
        .minecraft_version
        .clone()
        .or_else(|| minecraft_version_from_patches(&request.instance.path))
        .context("could not determine Minecraft version")?;
    let natives_dir = request.instance.path.join("natives");
    fs::create_dir_all(&natives_dir)?;

    let classpath = collect_classpath(&request.root, &request.instance.path, &patches, &natives_dir)?;
    if classpath.is_empty() {
        bail!("no libraries found for {}", request.instance.name);
    }

    let assets_root = request.root.join("assets");
    let asset_index = patches
        .iter()
        .rev()
        .find_map(|patch| patch.asset_index.as_ref().map(|index| index.id.clone()))
        .unwrap_or_else(|| minecraft_version.clone());

    let java = java_path(&cfg);
    let mut vars = BTreeMap::new();
    vars.insert("auth_access_token".into(), request.session.access_token.clone());
    vars.insert("auth_player_name".into(), request.session.selected_profile.name.clone());
    vars.insert("auth_uuid".into(), request.session.selected_profile.id.clone());
    vars.insert("clientid".into(), request.session.client_token.clone());
    vars.insert("classpath".into(), join_paths(&classpath)?);
    vars.insert("game_assets".into(), assets_root.to_string_lossy().to_string());
    vars.insert("game_directory".into(), request.instance.path.join("minecraft").to_string_lossy().to_string());
    vars.insert("launcher_name".into(), "ElyPrismLauncher".into());
    vars.insert("launcher_version".into(), env!("CARGO_PKG_VERSION").into());
    vars.insert("natives_directory".into(), natives_dir.to_string_lossy().to_string());
    vars.insert("user_properties".into(), "{}".into());
    vars.insert("user_type".into(), "legacy".into());
    vars.insert("version_name".into(), minecraft_version.clone());
    vars.insert("version_type".into(), "release".into());
    vars.insert("assets_index_name".into(), asset_index);

    let mut args = Vec::new();
    args.extend(default_jvm_args(&cfg, &natives_dir, &classpath)?);
    args.extend(authlib::jvm_arguments(&request.root)?);
    args.extend(argument_list(&patches, true, &vars));
    args.push(main_class);
    let game_args = argument_list(&patches, false, &vars);
    if game_args.is_empty() {
        args.extend(legacy_game_args(&patches, &vars));
    } else {
        args.extend(game_args);
    }

    let work_dir = request.instance.path.join("minecraft");
    fs::create_dir_all(&work_dir)?;
    Ok(LaunchPlan { java, work_dir, args })
}

fn load_patches(root: &Path, instance: &Path) -> Result<Vec<VersionPatch>> {
    let pack_bytes = fs::read(instance.join("mmc-pack.json"))?;
    let pack: PackFile = serde_json::from_slice(&pack_bytes)?;
    let mut patches = Vec::new();
    for component in pack.components {
        if let Some(patch) = read_patch(root, instance, &component.uid, component.version.as_deref())? {
            patches.push(patch);
        }
    }
    Ok(patches)
}

fn read_patch(root: &Path, instance: &Path, uid: &str, version: Option<&str>) -> Result<Option<VersionPatch>> {
    let mut candidates = Vec::new();
    if let Some(version) = version {
        candidates.push(instance.join("patches").join(format!("{uid}.json")));
        candidates.push(root.join("meta").join(uid).join(format!("{version}.json")));
    }
    candidates.push(root.join("meta").join(uid).join("index.json"));
    for path in candidates {
        if path.exists() {
            let bytes = fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
            return serde_json::from_slice(&bytes)
                .map(Some)
                .with_context(|| format!("failed to parse {}", path.display()));
        }
    }
    Ok(None)
}

fn collect_classpath(root: &Path, instance: &Path, patches: &[VersionPatch], natives_dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for patch in patches {
        for library in &patch.libraries {
            if !rules_allow(library.rules.as_deref()) {
                continue;
            }
            if let Some(artifact) = library.downloads.as_ref().and_then(|downloads| downloads.artifact.clone()) {
                add_library_path(root, instance, &artifact.path, &mut seen, &mut out);
            } else if !library.name.is_empty() {
                add_library_path(root, instance, &maven_path(&library.name), &mut seen, &mut out);
            }

            let native_key = library.natives.get(os_name()).map(|value| value.replace("${arch}", arch_bits()));
            if let Some(classifier) = native_key
                && let Some(artifact) = library.downloads.as_ref().and_then(|downloads| downloads.classifiers.get(&classifier))
            {
                let native_path = root.join("libraries").join(&artifact.path);
                if native_path.exists() {
                    extract_natives(&native_path, natives_dir)?;
                }
            }
        }
    }
    Ok(out)
}

fn add_library_path(root: &Path, instance: &Path, relative: &str, seen: &mut HashSet<PathBuf>, out: &mut Vec<PathBuf>) {
    let candidates = [root.join("libraries").join(relative), instance.join("libraries").join(relative)];
    for path in candidates {
        if path.exists() && seen.insert(path.clone()) {
            out.push(path);
            break;
        }
    }
}

fn extract_natives(jar: &Path, out_dir: &Path) -> Result<()> {
    let file = fs::File::open(jar)?;
    let mut zip = ZipArchive::new(file)?;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        let name = entry.name();
        if name.starts_with("META-INF/") || name.ends_with('/') {
            continue;
        }
        let Some(file_name) = Path::new(name).file_name() else { continue };
        let out = out_dir.join(file_name);
        let mut file = fs::File::create(out)?;
        std::io::copy(&mut entry, &mut file)?;
    }
    Ok(())
}

fn argument_list(patches: &[VersionPatch], jvm: bool, vars: &BTreeMap<String, String>) -> Vec<String> {
    patches
        .iter()
        .filter_map(|patch| patch.arguments.as_ref())
        .flat_map(|args| if jvm { &args.jvm } else { &args.game })
        .filter(|arg| argument_allowed(arg))
        .flat_map(argument_values)
        .map(|value| substitute(value, vars))
        .collect()
}

fn legacy_game_args(patches: &[VersionPatch], vars: &BTreeMap<String, String>) -> Vec<String> {
    patches
        .iter()
        .find_map(|patch| patch.minecraft_arguments.as_ref())
        .map(|args| args.split_whitespace().map(|value| substitute(value, vars)).collect())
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
        Argument::Plain(value) => vec![value],
        Argument::Ruled { value, .. } => match value {
            ArgumentValue::One(value) => vec![value],
            ArgumentValue::Many(values) => values.iter().map(String::as_str).collect(),
        },
    }
}

fn rules_allow(rules: Option<&[Rule]>) -> bool {
    let Some(rules) = rules else { return true };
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
        && arch != std::env::consts::ARCH
    {
        return false;
    }
    true
}

fn default_jvm_args(cfg: &BTreeMap<String, String>, natives_dir: &Path, classpath: &[PathBuf]) -> Result<Vec<String>> {
    let memory = cfg.get("MaxMemAlloc").map(String::as_str).unwrap_or("2048");
    Ok(vec![
        format!("-Xmx{memory}m"),
        format!("-Djava.library.path={}", natives_dir.display()),
        "-cp".into(),
        join_paths(classpath)?,
    ])
}

fn java_path(cfg: &BTreeMap<String, String>) -> PathBuf {
    cfg.get("JavaPath")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("java"))
}

fn join_paths(paths: &[PathBuf]) -> Result<String> {
    let joined = std::env::join_paths(paths).context("failed to join classpath")?;
    Ok(joined.to_string_lossy().to_string())
}

fn substitute(value: &str, vars: &BTreeMap<String, String>) -> String {
    let mut out = value.to_string();
    for (key, replacement) in vars {
        out = out.replace(&format!("${{{key}}}"), replacement);
    }
    out
}

fn maven_path(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return name.to_string();
    }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    format!("{group}/{artifact}/{version}/{artifact}-{version}.jar")
}

fn minecraft_version_from_patches(instance: &Path) -> Option<String> {
    let bytes = fs::read(instance.join("mmc-pack.json")).ok()?;
    let pack: PackFile = serde_json::from_slice(&bytes).ok()?;
    pack.components
        .into_iter()
        .find(|component| component.uid == "net.minecraft")
        .and_then(|component| component.version)
}

fn read_key_value_file(path: &Path) -> Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(path)?;
    let mut out = BTreeMap::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') || line.starts_with('[') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            out.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    Ok(out)
}

fn os_name() -> &'static str {
    match std::env::consts::OS {
        "windows" => "windows",
        "macos" => "osx",
        "linux" => "linux",
        other => other,
    }
}

fn arch_bits() -> &'static str {
    if std::mem::size_of::<usize>() == 8 { "64" } else { "32" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_maven_coordinates_to_library_path() {
        assert_eq!(
            maven_path("org.lwjgl:lwjgl:3.3.3"),
            "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"
        );
    }

    #[test]
    fn substitutes_known_variables() {
        let vars = BTreeMap::from([("name".into(), "Alex".into())]);
        assert_eq!(substitute("Hello ${name}", &vars), "Hello Alex");
    }
}
