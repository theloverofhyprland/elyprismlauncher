// SPDX-License-Identifier: GPL-3.0-only

//! Port of the merge/sort core of `launcher/meta/Version.cpp`,
//! `launcher/meta/VersionList.cpp` and `launcher/meta/Index.cpp`.
//!
//! The QObject/model plumbing (signals, rows, load tasks) stays in C++; what
//! remains here is the data semantics:
//! - `Version::mergeFromList` field-by-field adoption,
//! - `VersionList::setVersions` (sort by rawTime descending, lookup map,
//!   first `release` becomes the recommended one),
//! - `VersionList::merge`/`mergeFromIndex`,
//! - `getRecommendedForParent`/`getLatestForParent` with the
//!   `getBetterVersion` heuristic,
//! - `Index::merge` (first load replaces, later loads merge per-uid).
//!
//! Version ordering mirrors `Meta::Version::operator<`, which compares the
//! descriptor (the version string) through the `ely_version::Version`
//! three-way comparison.

use ely_metaformat::Require;
use ely_version::Version as Comparable;

/// Mirrors `class Meta::Version` (data fields).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MetaVersion {
    pub uid: String,
    pub version: String,
    pub version_type: String,
    pub time: String,
    pub time_epoch: Option<i64>,
    pub recommended: bool,
    pub volatile: bool,
    pub requires: Vec<Require>,
    pub conflicts: Vec<Require>,
    pub sha256: String,
    pub provides_recommendations: bool,
}

impl MetaVersion {
    pub fn new(uid: &str, version: &str) -> Self {
        Self { uid: uid.to_string(), version: version.to_string(), ..Default::default() }
    }

    /// Mirrors `Meta::Version::rawTime()` — the sort key.
    pub fn raw_time(&self) -> i64 {
        self.time_epoch.unwrap_or(0)
    }

    /// Mirrors `Meta::Version::descriptor()` — the comparable string.
    pub fn descriptor(&self) -> &str {
        &self.version
    }

    /// Mirrors `bool Meta::Version::operator<(const BaseVersion&)` via
    /// `toComparableVersion()`.
    pub fn cmp_version(&self, other: &MetaVersion) -> std::cmp::Ordering {
        Comparable::new(self.descriptor()).cmp(&Comparable::new(other.descriptor()))
    }

    /// Mirrors `void Meta::Version::mergeFromList(const Version::Ptr&)`.
    pub fn merge_from_list(&mut self, other: &MetaVersion) {
        if other.provides_recommendations && self.recommended != other.recommended {
            self.recommended = other.recommended;
        }
        if self.version_type != other.version_type {
            self.version_type = other.version_type.clone();
        }
        if self.time != other.time {
            self.time = other.time.clone();
            self.time_epoch = other.time_epoch;
        }
        if self.requires != other.requires {
            self.requires = other.requires.clone();
        }
        if self.conflicts != other.conflicts {
            self.conflicts = other.conflicts.clone();
        }
        if self.volatile != other.volatile {
            self.volatile = other.volatile;
        }
        if !other.sha256.is_empty() {
            self.sha256 = other.sha256.clone();
        }
    }

    /// Mirrors `void Meta::Version::merge(const Version::Ptr&)` — the data
    /// (`m_data`) half stays in C++ (the OneSix attach step).
    pub fn merge(&mut self, other: &MetaVersion) {
        self.merge_from_list(other);
    }
}

/// Mirrors `class Meta::VersionList` (data fields + the bookkeeping halves).
#[derive(Debug, Clone, Default)]
pub struct MetaVersionList {
    pub uid: String,
    pub name: String,
    pub sha256: String,
    /// sorted by rawTime descending (setVersions) or Version order (sortVersions)
    pub versions: Vec<MetaVersion>,
    lookup: std::collections::HashMap<String, usize>,
    pub recommended: Option<String>,
    pub external_recommends_versions: Vec<String>,
}

impl MetaVersionList {
    pub fn new(uid: &str) -> Self {
        Self { uid: uid.to_string(), ..Default::default() }
    }

    /// Mirrors `QString VersionList::humanReadable() const`.
    pub fn human_readable(&self) -> String {
        if self.name.is_empty() {
            self.uid.clone()
        } else {
            self.name.clone()
        }
    }

    /// Mirrors `void VersionList::sortVersions()` — by Version order.
    pub fn sort_versions(&mut self) {
        self.versions.sort_by(|a, b| a.cmp_version(b));
        self.rebuild_lookup();
    }

    fn rebuild_lookup(&mut self) {
        self.lookup = self
            .versions
            .iter()
            .enumerate()
            .map(|(i, v)| (v.version.clone(), i))
            .collect();
    }

    /// Mirrors `void VersionList::setVersions(const QList<Version::Ptr>&)`:
    /// sort by rawTime DESC, index, first `release` becomes recommended.
    pub fn set_versions(&mut self, versions: Vec<MetaVersion>) {
        self.versions = versions;
        self.versions.sort_by(|a, b| b.raw_time().cmp(&a.raw_time()));
        self.rebuild_lookup();
        // FIXME (C++): this is dumb, we have 'recommended' in the metadata
        self.recommended = self
            .versions
            .iter()
            .find(|v| v.version_type == "release")
            .map(|v| v.version.clone());
    }

    /// Mirrors `Version::Ptr VersionList::getVersion(const QString&)` —
    /// creates a stub entry when missing.
    pub fn get_version(&mut self, version: &str) -> usize {
        if let Some(idx) = self.lookup.get(version) {
            return *idx;
        }
        let idx = self.versions.len();
        self.versions.push(MetaVersion::new(&self.uid, version));
        self.lookup.insert(version.to_string(), idx);
        idx
    }

    /// Mirrors `bool VersionList::hasVersion(QString) const`.
    pub fn has_version(&self, version: &str) -> bool {
        self.versions.iter().any(|v| v.version == version)
    }

    /// Mirrors `void VersionList::mergeFromIndex(const VersionList::Ptr&)`.
    pub fn merge_from_index(&mut self, other: &MetaVersionList) {
        if self.name != other.name {
            self.name = other.name.clone();
        }
        if !other.sha256.is_empty() {
            self.sha256 = other.sha256.clone();
        }
    }

    /// Mirrors `void VersionList::merge(const VersionList::Ptr&)` — adopts
    /// name/sha256 and merges the versions (existing ones update in place).
    pub fn merge(&mut self, other: &MetaVersionList) {
        self.merge_from_index(other);
        if other.versions.is_empty() {
            // qWarning: "Empty list loaded ..."
            return;
        }
        for version in &other.versions {
            if let Some(existing) = self.lookup.get(&version.version).copied() {
                self.versions[existing].merge_from_list(version);
            } else {
                let idx = self.versions.len();
                self.versions.push(version.clone());
                self.lookup.insert(version.version.clone(), idx);
            }
        }
    }

    /// Mirrors `void VersionList::addExternalRecommends`.
    pub fn add_external_recommends(&mut self, recommends: &[String]) {
        self.external_recommends_versions.extend(recommends.iter().cloned());
    }

    /// Mirrors the `RecommendedRole` logic: metadata recommendation OR the
    /// external recommends list.
    pub fn is_recommended(&self, version: &str) -> bool {
        self.versions
            .iter()
            .find(|v| v.version == version)
            .map(|v| v.recommended)
            .unwrap_or(false)
            || self.external_recommends_versions.iter().any(|r| r == version)
    }

    /// Mirrors `JavaMajorRole` formatting ("java21" → "Java 21").
    pub fn java_major_display(&self, version: &str) -> String {
        if let Some(stripped) = version.strip_prefix("java") {
            format!("Java {stripped}")
        } else {
            version.to_string()
        }
    }

    fn requires_parent(&self, ver: &MetaVersion, uid: &str, version: &str) -> bool {
        ver.requires.iter().any(|r| r.uid == uid && r.equals_version == version)
    }

    /// Mirrors `Version::Ptr VersionList::getRecommendedForParent(uid, version)`.
    pub fn get_recommended_for_parent(&self, uid: &str, version: &str) -> Option<&MetaVersion> {
        self.versions
            .iter()
            .find(|ver| self.requires_parent(ver, uid, version) && ver.recommended)
    }

    /// Mirrors `Version::Ptr VersionList::getLatestForParent(uid, version)`.
    pub fn get_latest_for_parent(&self, uid: &str, version: &str) -> Option<&MetaVersion> {
        let mut latest: Option<&MetaVersion> = None;
        for ver in &self.versions {
            if self.requires_parent(ver, uid, version) {
                latest = Some(get_better_version(latest, ver));
            }
        }
        latest
    }
}

/// Mirrors `getBetterVersion` — same type: newer rawTime wins; otherwise
/// the `release` type wins.
fn get_better_version<'a>(a: Option<&'a MetaVersion>, b: &'a MetaVersion) -> &'a MetaVersion {
    let Some(a) = a else { return b };
    if a.version_type == b.version_type {
        return if a.raw_time() > b.raw_time() { a } else { b };
    }
    if a.version_type == "release" { a } else { b }
}

/// Mirrors `class Meta::Index` (data fields + merge).
#[derive(Debug, Clone, Default)]
pub struct MetaIndex {
    pub lists: Vec<MetaVersionList>,
    uids: std::collections::HashMap<String, usize>,
}

impl MetaIndex {
    /// Mirrors `bool Index::hasUid(const QString&) const`.
    pub fn has_uid(&self, uid: &str) -> bool {
        self.uids.contains_key(uid)
    }

    /// Mirrors `VersionList::Ptr Index::get(const QString&) const` (the
    /// non-creating lookup).
    pub fn get(&self, uid: &str) -> Option<&MetaVersionList> {
        self.uids.get(uid).map(|i| &self.lists[*i])
    }

    /// Mirrors `VersionList::Ptr Index::get(uid)` mutable access.
    pub fn get_mut(&mut self, uid: &str) -> Option<&mut MetaVersionList> {
        self.uids.get(uid).copied().map(|i| &mut self.lists[i])
    }

    /// Mirrors `void Index::merge(const std::shared_ptr<Index>&)`:
    /// the first load replaces everything; later loads merge per-uid lists
    /// or append new ones.
    pub fn merge(&mut self, other: MetaIndex) {
        if self.lists.is_empty() {
            self.lists = other.lists;
            self.rebuild_uids();
            return;
        }
        for list in other.lists {
            if self.uids.contains_key(&list.uid) {
                let idx = self.uids[&list.uid];
                self.lists[idx].merge_from_index(&list);
            } else {
                let idx = self.lists.len();
                self.uids.insert(list.uid.clone(), idx);
                self.lists.push(list);
            }
        }
    }

    fn rebuild_uids(&mut self) {
        self.uids = self
            .lists
            .iter()
            .enumerate()
            .map(|(i, l)| (l.uid.clone(), i))
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ely_metaformat::Require;

    fn ver(uid: &str, version: &str, time_epoch: i64, version_type: &str) -> MetaVersion {
        let mut v = MetaVersion::new(uid, version);
        v.time = time_epoch.to_string(); // distinct raw time so merge conditions fire
        v.time_epoch = Some(time_epoch);
        v.version_type = version_type.to_string();
        v
    }

    #[test]
    fn set_versions_sorts_by_time_desc_and_picks_release() {
        let mut list = MetaVersionList::new("net.minecraft");
        list.set_versions(vec![
            ver("net.minecraft", "1.20", 100, "snapshot"),
            ver("net.minecraft", "1.19", 300, "release"),
            ver("net.minecraft", "1.18", 200, "release"),
        ]);
        assert_eq!(list.versions[0].version, "1.19"); // newest first
        assert_eq!(list.recommended.as_deref(), Some("1.19")); // first release
    }

    #[test]
    fn version_merge_adopts_fields_conditionally() {
        let mut base = ver("u", "1.0", 100, "release");
        base.recommended = false;

        let mut other = ver("u", "1.0", 200, "snapshot");
        other.recommended = true;

        base.merge_from_list(&other);
        // providesRecommendations on other -> recommended adopted
        assert!(!base.recommended); // other did NOT provide recommendations
        assert_eq!(base.version_type, "snapshot");
        assert_eq!(base.time_epoch, Some(200));

        let mut other2 = ver("u", "1.0", 200, "release");
        other2.provides_recommendations = true;
        other2.recommended = true;
        base.merge_from_list(&other2);
        assert!(base.recommended); // now provided
    }

    #[test]
    fn version_list_merge_updates_and_appends() {
        let mut list = MetaVersionList::new("u");
        list.set_versions(vec![ver("u", "1.0", 100, "release")]);

        let mut other = MetaVersionList::new("u");
        other.name = "U List".into();
        other.sha256 = "abc".into();
        let mut v10 = ver("u", "1.0", 150, "release");
        v10.recommended = true;
        v10.provides_recommendations = true;
        other.set_versions(vec![v10, ver("u", "2.0", 200, "release")]);

        list.merge(&other);
        assert_eq!(list.name, "U List");
        assert_eq!(list.sha256, "abc");
        assert_eq!(list.versions.len(), 2);
        assert!(list.has_version("2.0"));
        // existing version merged in place
        let idx = list.get_version("1.0");
        assert!(list.versions[idx].recommended);
    }

    #[test]
    fn recommended_for_parent_and_latest_fallback() {
        let mut list = MetaVersionList::new("net.fabricmc.intermediary");
        let mut v1 = ver("u", "1.0", 100, "release");
        v1.requires = vec![Require {
            uid: "net.minecraft".into(),
            equals_version: "1.20.1".into(),
            suggests: String::new(),
        }];
        let mut v2 = ver("u", "2.0", 200, "snapshot");
        v2.requires = v1.requires.clone();
        list.set_versions(vec![v1, v2]);

        // no recommended-for-parent (neither is recommended) -> latest wins
        assert!(list.get_recommended_for_parent("net.minecraft", "1.20.1").is_none());
        // getBetterVersion: a "release" beats a newer snapshot
        let latest = list.get_latest_for_parent("net.minecraft", "1.20.1").unwrap();
        assert_eq!(latest.version, "1.0");

        // recommended flag makes the explicit lookup hit
        // (set_versions sorts by raw_time descending, so index 0 is the
        // 200-snapshot "2.0" — mark the 100-release "1.0" instead)
        let mut list2 = list.clone();
        list2.versions
            .iter_mut()
            .find(|v| v.version == "1.0")
            .unwrap()
            .recommended = true;
        assert_eq!(
            list2.get_recommended_for_parent("net.minecraft", "1.20.1").unwrap().version,
            "1.0"
        );
    }

    #[test]
    fn get_better_version_prefers_release_then_newer() {
        let r_new = ver("u", "1", 200, "release");
        let s_old = ver("u", "2", 100, "snapshot");
        assert_eq!(get_better_version(Some(&s_old), &r_new).version, "1");
        let r_old = ver("u", "1", 100, "release");
        let r_newer = ver("u", "2", 300, "release");
        assert_eq!(get_better_version(Some(&r_old), &r_newer).version, "2");
    }

    #[test]
    fn index_merge_first_load_replaces_later_merges() {
        let mut index = MetaIndex::default();
        let mut other = MetaIndex::default();
        other.lists.push(MetaVersionList::new("net.minecraft"));
        other.lists.push(MetaVersionList::new("org.lwjgl3"));

        index.merge(other);
        assert!(index.has_uid("net.minecraft"));
        assert!(index.has_uid("org.lwjgl3"));

        // second load: mergeFromIndex on existing, append new
        let mut second = MetaIndex::default();
        let mut mc = MetaVersionList::new("net.minecraft");
        mc.name = "Minecraft".into();
        second.lists.push(mc);
        second.lists.push(MetaVersionList::new("net.fabricmc.intermediary"));

        index.merge(second);
        assert_eq!(index.get("net.minecraft").unwrap().name, "Minecraft");
        assert!(index.has_uid("net.fabricmc.intermediary"));
        assert_eq!(index.lists.len(), 3);
    }

    #[test]
    fn java_major_display() {
        let list = MetaVersionList::new("java");
        assert_eq!(list.java_major_display("java21"), "Java 21");
        assert_eq!(list.java_major_display("1.8"), "1.8");
    }

    #[test]
    fn external_recommends() {
        let mut list = MetaVersionList::new("u");
        list.set_versions(vec![ver("u", "1.0", 100, "snapshot")]);
        assert!(!list.is_recommended("1.0"));
        list.add_external_recommends(&["1.0".to_string()]);
        assert!(list.is_recommended("1.0"));
    }
}
