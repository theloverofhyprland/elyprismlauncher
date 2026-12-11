// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/ModIndex.h/.cpp`: the provider/loader data
//! model shared by all modplatform backends.
//!
//! Ported: enums and their string conversions (`SideUtils`,
//! `DependencyTypeUtils`, `ProviderCapabilities`, `getModLoaderAsString/
//! FromString`), `IndexedVersionType`, `modLoaderTypesToList`,
//! `getMetaURL`, `getOverrideDeps`, `hasSingleModLoaderSelected`, and the
//! logic methods on `IndexedVersion`/`IndexedPack`.
//!
//! Not ported: the JSON (`QVariant`) field wrappers — the per-platform
//! parsers (`ModrinthAPI`, `FlameAPI`, ...) own the deserialization; here
//! the structs use plain Rust types.

use std::cmp::Ordering;

/// Mirrors `enum class ModLoaderType` (bit flags).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModLoaderType {
    None = 0,
    NeoForge = 1,
    Forge = 2,
    Cauldron = 4,
    LiteLoader = 8,
    Fabric = 16,
    Quilt = 32,
    DataPack = 64,
    Babric = 128,
    Bta = 256,
    LegacyFabric = 512,
    Ornithe = 1024,
    Rift = 2048,
}

/// Mirrors `ModLoaderTypes` — a bitmask of loaders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModLoaderTypes(pub u16);

impl ModLoaderTypes {
    pub fn contains(&self, t: ModLoaderType) -> bool {
        self.0 & (t as u16) != 0
    }
    pub fn insert(&mut self, t: ModLoaderType) {
        self.0 |= t as u16;
    }
}

/// Mirrors `modLoaderTypesToList` — iterates the fixed loader list.
pub fn mod_loader_types_to_list(flags: ModLoaderTypes) -> Vec<ModLoaderType> {
    const LOADER_LIST: [ModLoaderType; 11] = [
        ModLoaderType::NeoForge,
        ModLoaderType::Forge,
        ModLoaderType::Cauldron,
        ModLoaderType::LiteLoader,
        ModLoaderType::Quilt,
        ModLoaderType::Fabric,
        ModLoaderType::Babric,
        ModLoaderType::Bta,
        ModLoaderType::LegacyFabric,
        ModLoaderType::Ornithe,
        ModLoaderType::Rift,
    ];
    LOADER_LIST.iter().copied().filter(|t| flags.contains(*t)).collect()
}

/// Mirrors `enum class ResourceProvider`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceProvider {
    Modrinth,
    Flame,
}

/// Mirrors `enum class DependencyType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyType {
    Required,
    Optional,
    Incompatible,
    Embedded,
    Tool,
    Include,
    Unknown,
}

/// Mirrors `enum class Side` (bit flags).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    NoSide = 0,
    ClientSide = 1,
    ServerSide = 2,
    UniversalSide = 3,
}

/// Mirrors `IndexedVersionType` (Unknown=0, Release=1, Beta=2, Alpha=3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
pub enum IndexedVersionType {
    #[default]
    Unknown = 0,
    Release = 1,
    Beta = 2,
    Alpha = 3,
}

impl IndexedVersionType {
    pub fn is_valid(&self) -> bool {
        *self != IndexedVersionType::Unknown
    }

    /// Mirrors `toString()` — unknown types render as "unknown".
    pub fn to_str(&self) -> &'static str {
        match self {
            IndexedVersionType::Release => "release",
            IndexedVersionType::Beta => "beta",
            IndexedVersionType::Alpha => "alpha",
            IndexedVersionType::Unknown => "unknown",
        }
    }

    /// Mirrors `fromString` — unmapped names become Unknown.
    pub fn from_string(s: &str) -> Self {
        match s {
            "release" => IndexedVersionType::Release,
            "beta" => IndexedVersionType::Beta,
            "alpha" => IndexedVersionType::Alpha,
            _ => IndexedVersionType::Unknown,
        }
    }
}

/// Mirrors `namespace SideUtils`.
pub mod side_utils {
    use super::Side;
    pub fn to_string(side: Side) -> &'static str {
        match side {
            Side::ClientSide => "client",
            Side::ServerSide => "server",
            Side::UniversalSide => "both",
            Side::NoSide => "",
        }
    }
    /// C++ quirk: unknown strings map to UniversalSide, not NoSide.
    pub fn from_string(s: &str) -> Side {
        match s {
            "client" => Side::ClientSide,
            "server" => Side::ServerSide,
            "both" => Side::UniversalSide,
            _ => Side::UniversalSide,
        }
    }
}

/// Mirrors `namespace DependencyTypeUtils`.
pub mod dependency_type_utils {
    use super::DependencyType;
    pub fn to_string(t: DependencyType) -> &'static str {
        match t {
            DependencyType::Required => "REQUIRED",
            DependencyType::Optional => "OPTIONAL",
            DependencyType::Incompatible => "INCOMPATIBLE",
            DependencyType::Embedded => "EMBEDDED",
            DependencyType::Tool => "TOOL",
            DependencyType::Include => "INCLUDE",
            DependencyType::Unknown => "UNKNOWN",
        }
    }
    /// C++ uppercases the input before lookup; unknowns map to UNKNOWN.
    pub fn from_string(s: &str) -> DependencyType {
        match s.to_uppercase().as_str() {
            "REQUIRED" => DependencyType::Required,
            "OPTIONAL" => DependencyType::Optional,
            "INCOMPATIBLE" => DependencyType::Incompatible,
            "EMBEDDED" => DependencyType::Embedded,
            "TOOL" => DependencyType::Tool,
            "INCLUDE" => DependencyType::Include,
            _ => DependencyType::Unknown,
        }
    }
}

/// Mirrors `namespace ProviderCapabilities`.
pub mod provider_capabilities {
    use super::ResourceProvider;
    pub fn name(p: ResourceProvider) -> &'static str {
        match p {
            ResourceProvider::Modrinth => "modrinth",
            ResourceProvider::Flame => "curseforge",
        }
    }
    pub fn readable_name(p: ResourceProvider) -> &'static str {
        match p {
            ResourceProvider::Modrinth => "Modrinth",
            ResourceProvider::Flame => "CurseForge",
        }
    }
    pub fn hash_type(p: ResourceProvider) -> &'static [&'static str] {
        match p {
            ResourceProvider::Modrinth => &["sha512", "sha1"],
            // Try newer formats first, fall back to old format
            ResourceProvider::Flame => &["sha1", "md5", "murmur2"],
        }
    }
}

/// Mirrors `static_cast<ModLoaderType>(bits)` for single-loader bitmasks.
pub fn mod_loader_type_from_bits(bits: u16) -> Option<ModLoaderType> {
    const LIST: [ModLoaderType; 12] = [
        ModLoaderType::None,
        ModLoaderType::NeoForge,
        ModLoaderType::Forge,
        ModLoaderType::Cauldron,
        ModLoaderType::LiteLoader,
        ModLoaderType::Fabric,
        ModLoaderType::Quilt,
        ModLoaderType::DataPack,
        ModLoaderType::Babric,
        ModLoaderType::Bta,
        ModLoaderType::LegacyFabric,
        ModLoaderType::Ornithe,
    ];
    // Rift = 1 << 11 handled here to keep the array simple
    if bits == ModLoaderType::Rift as u16 {
        return Some(ModLoaderType::Rift);
    }
    LIST.iter().copied().find(|t| *t as u16 == bits)
}

/// Mirrors `getModLoaderAsString` — the DataPack loader has no string.
pub fn get_mod_loader_as_string(t: ModLoaderType) -> &'static str {
    match t {
        ModLoaderType::None => "", // C++ default: ""
        ModLoaderType::NeoForge => "neoforge",
        ModLoaderType::Forge => "forge",
        ModLoaderType::Cauldron => "cauldron",
        ModLoaderType::LiteLoader => "liteloader",
        ModLoaderType::Fabric => "fabric",
        ModLoaderType::Quilt => "quilt",
        ModLoaderType::DataPack => "datapack",
        ModLoaderType::Babric => "babric",
        ModLoaderType::Bta => "bta-babric",
        ModLoaderType::LegacyFabric => "legacy-fabric",
        ModLoaderType::Ornithe => "ornithe",
        ModLoaderType::Rift => "rift",
    }
}

/// Mirrors `getModLoaderFromString` — DataPack is absent from the reverse
/// map in C++ (returns the zero value), ported as `None`.
pub fn get_mod_loader_from_string(s: &str) -> Option<ModLoaderType> {
    match s {
        "neoforge" => Some(ModLoaderType::NeoForge),
        "forge" => Some(ModLoaderType::Forge),
        "cauldron" => Some(ModLoaderType::Cauldron),
        "liteloader" => Some(ModLoaderType::LiteLoader),
        "fabric" => Some(ModLoaderType::Fabric),
        "quilt" => Some(ModLoaderType::Quilt),
        "babric" => Some(ModLoaderType::Babric),
        "bta-babric" => Some(ModLoaderType::Bta),
        "legacy-fabric" => Some(ModLoaderType::LegacyFabric),
        "ornithe" => Some(ModLoaderType::Ornithe),
        "rift" => Some(ModLoaderType::Rift),
        _ => None,
    }
}

/// Mirrors `getMetaURL`.
pub fn get_meta_url(provider: ResourceProvider, project_id: &str) -> String {
    let base = match provider {
        ResourceProvider::Flame => "https://www.curseforge.com/projects/",
        ResourceProvider::Modrinth => "https://modrinth.com/mod/",
    };
    format!("{base}{project_id}")
}

/// Mirrors `getOverrideDeps` — the Quilt↔Fabric API override table.
#[derive(Debug, Clone)]
pub struct OverrideDep {
    pub quilt: &'static str,
    pub fabric: &'static str,
    pub slug: &'static str,
    pub provider: ResourceProvider,
}

pub fn get_override_deps() -> Vec<OverrideDep> {
    vec![
        OverrideDep { quilt: "634179", fabric: "306612", slug: "API", provider: ResourceProvider::Flame },
        OverrideDep { quilt: "720410", fabric: "308769", slug: "KotlinLibraries", provider: ResourceProvider::Flame },
        OverrideDep { quilt: "qvIfYCYJ", fabric: "P7dR8mSH", slug: "API", provider: ResourceProvider::Modrinth },
        OverrideDep { quilt: "lwVhp9o5", fabric: "Ha28R6CL", slug: "KotlinLibraries", provider: ResourceProvider::Modrinth },
    ]
}

/// Mirrors `constexpr bool hasSingleModLoaderSelected(ModLoaderTypes)`.
pub fn has_single_mod_loader_selected(l: ModLoaderTypes) -> bool {
    let x = l.0;
    x != 0 && (x & (x - 1)) == 0
}

/// Mirrors `struct Dependency` (addonId flattened to a string).
#[derive(Debug, Clone, PartialEq)]
pub struct Dependency {
    pub addon_id: String,
    pub dep_type: DependencyType,
    pub version: String,
}

/// Mirrors `struct IndexedVersion` (the fields the logic touches).
#[derive(Debug, Clone, Default)]
pub struct IndexedVersion {
    pub addon_id: String,
    pub file_id: String,
    pub version: String,
    pub version_number: String,
    pub version_type: IndexedVersionType,
    pub mc_version: Vec<String>,
    pub download_url: String,
    pub date: String,
    pub file_name: String,
    pub loaders: ModLoaderTypes,
    pub hash_type: String,
    pub hash: String,
    pub is_preferred: bool,
    pub changelog: String,
    pub dependencies: Vec<Dependency>,
    pub side: Side,
    // For internal use, not provided by APIs
    pub is_currently_selected: bool,
}

impl IndexedVersion {
    /// Mirrors `QString getVersionDisplayString() const`.
    pub fn get_version_display_string(&self) -> String {
        let release_type = if self.version_type.is_valid() {
            format!(" [{}]", self.version_type.to_str())
        } else {
            String::new()
        };
        let version_str = if !self.version.contains(&self.version_number) {
            self.version_number.as_str()
        } else {
            ""
        };
        let mut game_version = String::new();
        for v in &self.mc_version {
            if self.version.contains(v.as_str()) {
                game_version = String::new();
                break;
            }
            if game_version.is_empty() {
                game_version = format!(" for {v}");
            }
        }
        format!("{}{} — {}{}", self.version, game_version, version_str, release_type)
    }
}

/// Mirrors `struct ModpackAuthor`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModpackAuthor {
    pub name: String,
    pub url: String,
}

/// Mirrors `struct DonationData`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DonationData {
    pub id: String,
    pub platform: String,
    pub url: String,
}

/// Mirrors `struct ExtraPackData`.
#[derive(Debug, Clone, Default)]
pub struct ExtraPackData {
    pub donate: Vec<DonationData>,
    pub issues_url: String,
    pub source_url: String,
    pub wiki_url: String,
    pub discord_url: String,
    pub status: String,
    pub body: String,
}

/// Mirrors `struct IndexedPack`.
#[derive(Debug, Clone, Default)]
pub struct IndexedPack {
    pub addon_id: String,
    pub provider: Option<ResourceProvider>,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub authors: Vec<ModpackAuthor>,
    pub logo_name: String,
    pub logo_url: String,
    pub website_url: String,
    pub side: Side,
    pub versions_loaded: bool,
    pub versions: Vec<IndexedVersion>,
    pub extra_data_loaded: bool,
    pub extra_data: ExtraPackData,
    // For internal use, not provided by APIs
}

impl IndexedPack {
    /// Mirrors `bool isVersionSelected(int) const`.
    pub fn is_version_selected(&self, index: usize) -> bool {
        if !self.versions_loaded {
            return false;
        }
        self.versions.get(index).map(|v| v.is_currently_selected).unwrap_or(false)
    }

    /// Mirrors `bool isAnyVersionSelected() const`.
    pub fn is_any_version_selected(&self) -> bool {
        self.versions_loaded && self.versions.iter().any(|v| v.is_currently_selected)
    }
}

/// Ordering helper mirroring `IndexedVersionType::operator<=>` semantics for
/// sorting version lists by type.
pub fn cmp_version_type(a: &IndexedVersionType, b: &IndexedVersionType) -> Ordering {
    (*a as u8).cmp(&(*b as u8))
}


/// Mirrors `enum class ResourceType` (modplatform/ResourceType.h).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceType {
    Mod,
    ResourcePack,
    ShaderPack,
    Modpack,
    DataPack,
    World,
    Screenshots,
    TexturePack,
    Unknown,
}

/// Ordering helper mirroring `IndexedVersionType::operator<=>` semantics for
/// sorting version lists by type.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_type_roundtrip_and_unknown() {
        assert_eq!(IndexedVersionType::from_string("release"), IndexedVersionType::Release);
        assert_eq!(IndexedVersionType::from_string("beta").to_str(), "beta");
        assert_eq!(IndexedVersionType::from_string("weird"), IndexedVersionType::Unknown);
        assert_eq!(IndexedVersionType::Unknown.to_str(), "unknown");
        assert!(IndexedVersionType::Release.is_valid());
        assert!(!IndexedVersionType::Unknown.is_valid());
    }

    #[test]
    fn side_utils_keep_the_cpp_default() {
        assert_eq!(side_utils::from_string("client"), Side::ClientSide);
        // quirk: unknown -> UniversalSide
        assert_eq!(side_utils::from_string("what"), Side::UniversalSide);
        assert_eq!(side_utils::to_string(Side::UniversalSide), "both");
    }

    #[test]
    fn dependency_type_is_case_insensitive() {
        assert_eq!(dependency_type_utils::from_string("optional"), DependencyType::Optional);
        assert_eq!(dependency_type_utils::from_string("OPTIONAL"), DependencyType::Optional);
        assert_eq!(dependency_type_utils::from_string("nope"), DependencyType::Unknown);
    }

    #[test]
    fn provider_capabilities() {
        assert_eq!(provider_capabilities::name(ResourceProvider::Modrinth), "modrinth");
        assert_eq!(provider_capabilities::readable_name(ResourceProvider::Flame), "CurseForge");
        assert_eq!(
            provider_capabilities::hash_type(ResourceProvider::Flame),
            &["sha1", "md5", "murmur2"]
        );
    }

    #[test]
    fn loader_string_roundtrip_skips_datapack() {
        assert_eq!(get_mod_loader_from_string("bta-babric"), Some(ModLoaderType::Bta));
        // quirk: DataPack has no reverse mapping in the C++
        assert_eq!(get_mod_loader_from_string("datapack"), None);
        assert_eq!(get_mod_loader_as_string(ModLoaderType::DataPack), "datapack");
    }

    #[test]
    fn loader_flags_to_list_in_order() {
        let mut flags = ModLoaderTypes::default();
        flags.insert(ModLoaderType::Fabric);
        flags.insert(ModLoaderType::Quilt);
        flags.insert(ModLoaderType::Forge);
        let list = mod_loader_types_to_list(flags);
        assert_eq!(list, vec![ModLoaderType::Forge, ModLoaderType::Quilt, ModLoaderType::Fabric]);
    }

    #[test]
    fn single_loader_check() {
        assert!(has_single_mod_loader_selected(ModLoaderTypes(ModLoaderType::Fabric as u16)));
        assert!(!has_single_mod_loader_selected(ModLoaderTypes(
            ModLoaderType::Fabric as u16 | ModLoaderType::Forge as u16
        )));
        assert!(!has_single_mod_loader_selected(ModLoaderTypes(0)));
    }

    #[test]
    fn meta_urls() {
        assert_eq!(get_meta_url(ResourceProvider::Flame, "123"), "https://www.curseforge.com/projects/123");
        assert_eq!(get_meta_url(ResourceProvider::Modrinth, "abc"), "https://modrinth.com/mod/abc");
    }

    #[test]
    fn override_deps_table() {
        let deps = get_override_deps();
        assert_eq!(deps.len(), 4);
        assert_eq!(deps[0].slug, "API");
    }

    #[test]
    fn version_display_string() {
        let mut v = IndexedVersion::default();
        v.version = "1.2.3".into();
        v.version_number = "1.2.3".into();
        assert_eq!(v.get_version_display_string(), "1.2.3 — ");

        v.version_type = IndexedVersionType::Beta;
        assert_eq!(v.get_version_display_string(), "1.2.3 —  [beta]");

        v.version_number = "v1.2.3".into();
        assert_eq!(v.get_version_display_string(), "1.2.3 — v1.2.3 [beta]");

        v.mc_version = vec!["1.20.1".into()];
        assert_eq!(v.get_version_display_string(), "1.2.3 for 1.20.1 — v1.2.3 [beta]");

        v.version = "1.2.3 for 1.20.1".into();
        assert_eq!(v.get_version_display_string(), "1.2.3 for 1.20.1 — v1.2.3 [beta]");
    }

    #[test]
    fn pack_selection_guards() {
        let mut p = IndexedPack::default();
        assert!(!p.is_any_version_selected()); // versions not loaded
        p.versions_loaded = true;
        p.versions.push(IndexedVersion { is_currently_selected: false, ..Default::default() });
        assert!(!p.is_version_selected(0));
        assert!(!p.is_any_version_selected());
        p.versions[0].is_currently_selected = true;
        assert!(p.is_version_selected(0));
        assert!(p.is_any_version_selected());
        assert!(!p.is_version_selected(5)); // out of range
    }
}
