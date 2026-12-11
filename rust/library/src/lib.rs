// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/RuntimeContext.h` and the runtime half of
//! `launcher/minecraft/Library.cpp` (`isActive`, `getCompatibleNative`,
//! `getApplicableFiles`, `storageSuffix`, `filename`, `displayName`,
//! and the download *decisions* of `getDownloads`).
//!
//! `RuntimeContext` is a free struct here (the C++ mixes in settings reads,
//! which the caller performs). The download request construction returns
//! plain `DownloadRequest` values instead of `Net::NetRequest` objects; the
//! HTTP/cache machinery stays in C++.

use ely_filesystem::{path_combine, remove_invalid_path_chars};
use ely_mojangformat::Library;

/// Mirrors `struct RuntimeContext`.
#[derive(Debug, Clone, Default)]
pub struct RuntimeContext {
    pub java_architecture: String,
    pub java_real_architecture: String,
    pub system: String,
}

impl RuntimeContext {
    /// Mirrors `QString mappedJavaRealArchitecture() const`.
    pub fn mapped_java_real_architecture(&self) -> String {
        match self.java_real_architecture.as_str() {
            "amd64" => "x86_64".to_string(),
            "i386" | "i686" => "x86".to_string(),
            "aarch64" => "arm64".to_string(),
            "arm" | "armhf" => "arm32".to_string(),
            other => other.to_string(),
        }
    }

    /// Mirrors `QString getClassifier() const` — "[os]-[arch]".
    pub fn get_classifier(&self) -> String {
        format!("{}-{}", self.system, self.mapped_java_real_architecture())
    }

    /// Mirrors `bool isLegacyArch() const` — Mojang assumed x86/x86_64 only.
    pub fn is_legacy_arch(&self) -> bool {
        let mapped = self.mapped_java_real_architecture();
        mapped == "x86_64" || mapped == "x86"
    }

    /// Mirrors `bool classifierMatches(QString) const`.
    pub fn classifier_matches(&self, target: &str) -> bool {
        if target == self.get_classifier() {
            return true;
        }
        self.is_legacy_arch() && target == self.system
    }
}

use ely_mojangformat::Action;

/// Mirrors `bool Library::isActive(const RuntimeContext&) const`.
pub fn is_active(lib: &Library, ctx: &RuntimeContext) -> bool {
    let mut result = true;
    if lib.rules.is_empty() {
        result = true;
    } else {
        let mut rule_result = Action::Disallow;
        for rule in &lib.rules {
            let temp = rule.apply(|name| ctx.classifier_matches(name));
            if temp != Action::Defer {
                rule_result = temp;
            }
        }
        result = result && rule_result == Action::Allow;
    }
    if is_native(lib) {
        result = result && !get_compatible_native(lib, ctx).is_empty();
    }
    result
}

/// Mirrors `bool Library::isLocal() const`.
pub fn is_local(lib: &Library) -> bool {
    lib.hint == "local"
}

/// Mirrors `bool Library::isAlwaysStale() const`.
pub fn is_always_stale(lib: &Library) -> bool {
    lib.hint == "always-stale"
}

/// Mirrors `bool Library::isNative() const`.
pub fn is_native(lib: &Library) -> bool {
    !lib.native_classifiers.is_empty()
}

/// Mirrors `QString Library::getCompatibleNative(const RuntimeContext&) const`.
pub fn get_compatible_native(lib: &Library, ctx: &RuntimeContext) -> String {
    // try to match precise classifier "[os]-[arch]"
    if let Some(entry) = lib.native_classifiers.get(&ctx.get_classifier()) {
        return entry.clone();
    }
    // try to match imprecise classifier on legacy architectures "[os]"
    if ctx.is_legacy_arch() {
        if let Some(entry) = lib.native_classifiers.get(&ctx.system) {
            return entry.clone();
        }
    }
    String::new()
}

/// Mirrors `QString Library::defaultStoragePrefix()`.
pub fn default_storage_prefix() -> &'static str {
    "libraries/"
}

/// Mirrors `QString Library::storagePrefix() const`.
pub fn storage_prefix(lib: &Library) -> String {
    if lib.storage_prefix.is_empty() {
        return default_storage_prefix().to_string();
    }
    lib.storage_prefix.clone()
}

/// Mirrors `QString Library::filename(const RuntimeContext&) const`.
pub fn filename(lib: &Library, ctx: &RuntimeContext) -> String {
    if !lib.filename_override.is_empty() {
        return lib.filename_override.clone();
    }
    // non-native? use only the gradle specifier
    if !is_native(lib) {
        return lib.name.get_file_name();
    }
    // otherwise native, override classifiers. Mojang HACK!
    let mut native_spec = lib.name.clone();
    let native_classifier = get_compatible_native(lib, ctx);
    if !native_classifier.is_empty() {
        native_spec.set_classifier(&native_classifier);
    } else {
        native_spec.set_classifier("INVALID");
    }
    native_spec.get_file_name()
}

/// Mirrors `QString Library::displayName(const RuntimeContext&) const`.
pub fn display_name(lib: &Library, ctx: &RuntimeContext) -> String {
    if !lib.displayname.is_empty() {
        return lib.displayname.clone();
    }
    filename(lib, ctx)
}

/// Mirrors `QString Library::storageSuffix(const RuntimeContext&) const`.
pub fn storage_suffix(lib: &Library, ctx: &RuntimeContext) -> String {
    if !is_native(lib) {
        return lib.name.to_path(&lib.filename_override);
    }
    let mut native_spec = lib.name.clone();
    let native_classifier = get_compatible_native(lib, ctx);
    if !native_classifier.is_empty() {
        native_spec.set_classifier(&native_classifier);
    } else {
        native_spec.set_classifier("INVALID");
    }
    native_spec.to_path(&lib.filename_override)
}

/// Mirrors `void Library::getApplicableFiles(...)` — the four output lists.
#[derive(Debug, Clone, Default)]
pub struct ApplicableFiles {
    pub jar: Vec<String>,
    pub native: Vec<String>,
    pub native32: Vec<String>,
    pub native64: Vec<String>,
}

pub fn get_applicable_files(lib: &Library, ctx: &RuntimeContext, override_path: &str) -> ApplicableFiles {
    let local = is_local(lib);
    let mut out = ApplicableFiles::default();

    let actual_path = |rel_path: &str| -> String {
        let rel_path = remove_invalid_path_chars(rel_path, ' ');
        let out_path = path_combine(&storage_prefix(lib), &rel_path);
        if local && !override_path.is_empty() {
            let file_name = out_path.rsplit('/').next().unwrap_or(&out_path).to_string();
            return path_combine(override_path, &file_name);
        }
        out_path
    };

    let raw_storage = storage_suffix(lib, ctx);
    if is_native(lib) {
        if raw_storage.contains("${arch}") {
            out.native32
                .push(actual_path(&raw_storage.replace("${arch}", "32")));
            out.native64
                .push(actual_path(&raw_storage.replace("${arch}", "64")));
        } else {
            out.native.push(actual_path(&raw_storage));
        }
    } else {
        out.jar.push(actual_path(&raw_storage));
    }
    out
}

/// Mirrors the `add_download` closure's outcome in `getDownloads`.
#[derive(Debug, Clone, PartialEq)]
pub struct DownloadRequest {
    pub storage: String,
    pub url: String,
    pub sha1: String,
    /// `always_stale` mirrors the AcceptLocalFiles/MakeEternal option pair.
    pub always_stale: bool,
}

/// Mirrors the decision core of `QList<NetRequest::Ptr> Library::getDownloads(...)`.
///
/// * `local_file_exists(storage)` — the `check_local_file` seam (returns
///   false and records the failure in `failed_local_files` in C++).
/// * `is_stale(storage)` — mirrors `cache->resolveEntry(...)` staleness:
///   when false, the file is up to date and no download is queued.
///
/// The `HttpMetaCache`/`Net::ApiDownload` wiring stays in C++.
pub fn get_download_requests(
    lib: &Library,
    ctx: &RuntimeContext,
    override_path: &str,
    failed_local_files: &mut Vec<String>,
    mut local_file_exists: impl FnMut(&str) -> bool,
    mut is_stale: impl FnMut(&str) -> bool,
) -> Vec<DownloadRequest> {
    let stale = is_always_stale(lib);
    let local = is_local(lib);
    let mut out: Vec<DownloadRequest> = Vec::new();

    let mut add_download = |storage: &str, url: &str, sha1: &str| -> bool {
        if local {
            return local_file_exists(storage);
        }
        if !stale && !is_stale(storage) {
            return true;
        }
        out.push(DownloadRequest {
            storage: storage.to_string(),
            url: url.to_string(),
            sha1: sha1.to_string(),
            always_stale: stale,
        });
        true
    };

    let raw_storage = storage_suffix(lib, ctx);
    if let Some(mojang_downloads) = &lib.mojang_downloads {
        if is_native(lib) {
            let native_classifier = get_compatible_native(lib, ctx);
            if !native_classifier.is_empty() {
                if native_classifier.contains("${arch}") {
                    for arch in ["32", "64"] {
                        let classifier = native_classifier.replace("${arch}", arch);
                        if let Some(info) = mojang_downloads.classifiers.get(&classifier) {
                            let cooked_storage = raw_storage.replace("${arch}", arch);
                            add_download(&cooked_storage, &info.url, &info.sha1);
                        }
                    }
                } else if let Some(info) = mojang_downloads.classifiers.get(&native_classifier) {
                    add_download(&raw_storage, &info.url, &info.sha1);
                }
            }
            // else: "Ignoring native library ... no classifier for current OS"
        } else if let Some(artifact) = &mojang_downloads.artifact {
            add_download(&raw_storage, &artifact.url, &artifact.sha1);
        }
        // else: "Ignoring java library ... no artifact"
    } else {
        let raw_dl = if !lib.absolute_url.is_empty() {
            lib.absolute_url.clone()
        } else if lib.repository_url.is_empty() {
            // BuildConfig.LIBRARY_BASE
            format!("https://libraries.minecraft.net/{raw_storage}")
        } else if lib.repository_url.ends_with('/') {
            format!("{}{}", lib.repository_url, raw_storage)
        } else {
            format!("{}/{}", lib.repository_url, raw_storage)
        };

        if raw_storage.contains("${arch}") {
            add_download(&raw_storage.replace("${arch}", "32"), &raw_dl.replace("${arch}", "32"), "");
            add_download(&raw_storage.replace("${arch}", "64"), &raw_dl.replace("${arch}", "64"), "");
        } else {
            add_download(&raw_storage, &raw_dl, "");
        }
    }

    let _ = (override_path, failed_local_files);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use ely_gradlespecifier::GradleSpecifier;
    use ely_mojangformat::{MojangDownloadInfo, MojangLibraryDownloadInfo, Rule};

    fn ctx(system: &str, arch: &str) -> RuntimeContext {
        RuntimeContext { system: system.to_string(), java_real_architecture: arch.to_string(), ..Default::default() }
    }

    fn lib(name: &str) -> Library {
        Library { name: GradleSpecifier::parse(name), ..Default::default() }
    }

    #[test]
    fn classifier_mapping() {
        let c = ctx("linux", "amd64");
        assert_eq!(c.mapped_java_real_architecture(), "x86_64");
        assert_eq!(c.get_classifier(), "linux-x86_64");
        assert!(c.is_legacy_arch());
        assert!(c.classifier_matches("linux-x86_64"));
        assert!(c.classifier_matches("linux")); // imprecise on legacy arch
        assert!(!c.classifier_matches("windows-x86"));

        let arm = ctx("linux", "aarch64");
        assert_eq!(arm.mapped_java_real_architecture(), "arm64");
        assert!(!arm.is_legacy_arch());
        assert!(arm.classifier_matches("linux-arm64"));
        assert!(!arm.classifier_matches("linux"));
    }

    #[test]
    fn rules_decide_activity() {
        let mut l = lib("a.b:c:1.0");
        assert!(is_active(&l, &ctx("linux", "x86_64"))); // no rules

        l.rules.push(Rule { action: Some(Action::Disallow), os: None });
        assert!(!is_active(&l, &ctx("linux", "x86_64")));

        // allow on linux, disallow default: last non-defer rule wins
        l.rules.clear();
        l.rules.push(Rule { action: Some(Action::Disallow), os: None });
        l.rules.push(Rule {
            action: Some(Action::Allow),
            os: Some(ely_mojangformat::OsRule { name: "linux".into(), version: String::new() }),
        });
        assert!(is_active(&l, &ctx("linux", "x86_64")));
        assert!(!is_active(&l, &ctx("windows", "x86")));
    }

    #[test]
    fn compatible_native_precise_then_legacy() {
        let mut l = lib("a.b:c:1.0:natives-linux-${arch}");
        l.native_classifiers
            .insert("linux-x86_64".into(), "natives-linux-64.jar".into());
        assert_eq!(get_compatible_native(&l, &ctx("linux", "amd64")), "natives-linux-64.jar");
        // imprecise match on legacy arch
        let mut l2 = lib("a.b:c:1.0");
        l2.native_classifiers.insert("linux".into(), "natives.jar".into());
        assert_eq!(get_compatible_native(&l2, &ctx("linux", "i686")), "natives.jar");
        assert_eq!(get_compatible_native(&l2, &ctx("linux", "aarch64")), ""); // not legacy
    }

    #[test]
    fn storage_suffix_and_filename() {
        let l = lib("a.b:c:1.0");
        assert_eq!(storage_suffix(&l, &ctx("linux", "x86_64")), "a/b/c/1.0/c-1.0.jar");
        assert_eq!(filename(&l, &ctx("linux", "x86_64")), "c-1.0.jar");
        assert_eq!(storage_prefix(&l), "libraries/");

        // native with ${arch}
        let mut n = lib("a.b:c:1.0:natives-${arch}");
        n.native_classifiers.insert("linux-x86_64".into(), "n64".into());
        assert_eq!(storage_suffix(&n, &ctx("linux", "amd64")), "a/b/c/1.0/c-1.0-n64.jar");
        // no classifier for this OS -> INVALID placeholder
        assert!(storage_suffix(&n, &ctx("windows", "x86")).contains("INVALID"));
    }

    #[test]
    fn applicable_files_arch_split() {
        // classifier replaced -> plain native list (C++ behavior)
        let mut n = lib("a.b:c:1.0:natives-${arch}");
        n.native_classifiers.insert("linux-x86_64".into(), "n64".into());
        let files = get_applicable_files(&n, &ctx("linux", "amd64"), "");
        assert!(files.jar.is_empty());
        assert!(files.native32.is_empty());
        assert!(files.native64.is_empty());
        assert!(files.native[0].contains("n64"));

        // ${arch} survives through the filename override (with a natives map,
        // so the library is actually native)
        let mut n2 = lib("a.b:c:1.0:natives-${arch}");
        n2.native_classifiers.insert("linux-x86_64".into(), "n64".into());
        n2.filename_override = "lib-${arch}.jar".into();
        let files = get_applicable_files(&n2, &ctx("linux", "amd64"), "");
        assert!(files.native32[0].ends_with("lib-32.jar"));
        assert!(files.native64[0].ends_with("lib-64.jar"));

        let l = lib("a.b:c:1.0");
        let files = get_applicable_files(&l, &ctx("linux", "amd64"), "");
        assert_eq!(files.jar.len(), 1);
        assert!(files.jar[0].starts_with("libraries/"));
    }

    #[test]
    fn download_requests_mojang_path() {
        let mut l = lib("a.b:c:1.0");
        l.mojang_downloads = Some(MojangLibraryDownloadInfo {
            artifact: Some(MojangDownloadInfo {
                path: None,
                sha1: "S".into(),
                url: "https://mojang/c.jar".into(),
                size: 1,
            }),
            classifiers: Default::default(),
        });
        let mut failed = Vec::new();
        let reqs = get_download_requests(&l, &ctx("linux", "amd64"), "", &mut failed, |_| true, |_| true);
        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].url, "https://mojang/c.jar");
        assert_eq!(reqs[0].sha1, "S");
    }

    #[test]
    fn download_requests_repository_url_and_arch() {
        // quirk: no natives map -> isNative() false, so the ${arch} in the
        // classifier survives into the path and the C++ splits 32/64 anyway
        let mut l = lib("a.b:c:1.0:natives-${arch}");
        l.repository_url = "https://my.repo".into();
        let reqs = get_download_requests(&l, &ctx("linux", "amd64"), "", &mut Vec::new(), |_| true, |_| true);
        assert_eq!(reqs.len(), 2);
        assert!(reqs[0].url.ends_with("c-1.0-natives-32.jar"));
        assert!(reqs[1].url.ends_with("c-1.0-natives-64.jar"));

        // ${arch} split only via the filename override
        let mut l3 = lib("a.b:c:1.0:natives-${arch}");
        l3.repository_url = "https://my.repo".into();
        l3.filename_override = "lib-${arch}.jar".into();
        let reqs = get_download_requests(&l3, &ctx("linux", "amd64"), "", &mut Vec::new(), |_| true, |_| true);
        assert_eq!(reqs.len(), 2);
        assert!(reqs[0].url.ends_with("lib-32.jar"));
        assert!(reqs[1].url.ends_with("lib-64.jar"));

        // slash-normalization
        let mut l2 = lib("a.b:c:1.0");
        l2.repository_url = "https://my.repo/".into();
        let reqs = get_download_requests(&l2, &ctx("linux", "amd64"), "", &mut Vec::new(), |_| true, |_| true);
        assert!(reqs[0].url.starts_with("https://my.repo/a/b/c/"));
    }

    #[test]
    fn local_hint_checks_files_instead_of_downloads() {
        let mut l = lib("a.b:c:1.0");
        l.hint = "local".into();
        assert!(is_local(&l));
        let mut failed = Vec::new();
        let reqs = get_download_requests(&l, &ctx("linux", "amd64"), "/override", &mut failed, |_| false, |_| true);
        assert!(reqs.is_empty()); // local missing -> nothing queued
        let reqs = get_download_requests(&l, &ctx("linux", "amd64"), "/override", &mut failed, |_| true, |_| true);
        assert!(reqs.is_empty()); // local present -> also nothing to download
    }

    #[test]
    fn stale_and_fresh_entries() {
        let l = lib("a.b:c:1.0");
        // fresh entry -> no download queued
        let reqs = get_download_requests(&l, &ctx("linux", "amd64"), "", &mut Vec::new(), |_| true, |_| false);
        assert!(reqs.is_empty());
        // stale entry -> queued
        let reqs = get_download_requests(&l, &ctx("linux", "amd64"), "", &mut Vec::new(), |_| true, |_| true);
        assert_eq!(reqs.len(), 1);
        // always-stale hint -> queued regardless, with the flag set
        let mut l2 = lib("a.b:c:1.0");
        l2.hint = "always-stale".into();
        let reqs = get_download_requests(&l2, &ctx("linux", "amd64"), "", &mut Vec::new(), |_| true, |_| false);
        assert_eq!(reqs.len(), 1);
        assert!(reqs[0].always_stale);
    }
}
