// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `BaseVersion` from `launcher/BaseVersion.h`.
//! Uses the existing `ely_version` crate for version parsing.

use crate::version::Version;

/// Base version data. Mirrors `BaseVersion` (minimal subset for Phase 1).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BaseVersion {
    pub name: String,
    pub version: Version,
    pub requires: Vec<String>,
    pub conflicts: Vec<String>,
    pub main_class: String,
    pub arguments: Vec<String>,
    pub libraries: Vec<String>,
    pub assets: String,
    pub asset_index: String,
    pub id: String,
    pub time: String,
    pub release_time: String,
    pub type_: String,
}

impl BaseVersion {
    pub fn new(name: String, version: Version) -> Self {
        Self {
            name,
            version,
            ..Default::default()
        }
    }
}

/// Version list base. Mirrors `BaseVersionList` (minimal subset).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct BaseVersionList {
    pub versions: Vec<BaseVersion>,
}

impl BaseVersionList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_version(&mut self, version: BaseVersion) {
        self.versions.push(version);
    }

    pub fn get_version(&self, name: &str) -> Option<&BaseVersion> {
        self.versions.iter().find(|v| v.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_version() {
        let v = BaseVersion::new("1.20.1".to_string(), crate::version::Version::new("1.20.1"));
        assert_eq!(v.name, "1.20.1");
    }

    #[test]
    fn test_version_list() {
        let mut list = BaseVersionList::new();
        list.add_version(BaseVersion::new("1.20.1".to_string(), crate::version::Version::new("1.20.1")));
        assert_eq!(list.versions.len(), 1);
        assert!(list.get_version("1.20.1").is_some());
    }
}