// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JavaInstall` from `launcher/java/JavaInstall.h`.
//! Represents a Java installation with version, architecture, and path.

use crate::java_version::JavaVersion;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Java installation. Mirrors `JavaInstall`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JavaInstall {
    pub id: JavaVersion,
    pub arch: String,
    pub path: PathBuf,
    pub is_64bit: bool,
}

impl JavaInstall {
    pub fn new(id: JavaVersion, arch: String, path: PathBuf) -> Self {
        let is_64bit = arch.contains("64") || arch == "x86_64" || arch == "aarch64";
        Self {
            id,
            arch,
            path,
            is_64bit,
        }
    }

    pub fn from_path(path: PathBuf) -> Self {
        let arch = if cfg!(target_arch = "x86_64") { "x86_64" } else { "x86" }.to_string();
        let id = JavaVersion::new("unknown".to_string());
        Self::new(id, arch, path)
    }

    pub fn descriptor(&self) -> String {
        self.id.to_string()
    }

    pub fn name(&self) -> String {
        self.id.to_string()
    }

    pub fn type_string(&self) -> String {
        self.arch.clone()
    }

    pub fn executable_path(&self) -> PathBuf {
        self.path.join(if cfg!(windows) { "java.exe" } else { "java" })
    }

    pub fn is_valid(&self) -> bool {
        self.executable_path().exists()
    }
}

impl PartialEq for JavaInstall {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.arch == other.arch && self.path == other.path
    }
}

impl Eq for JavaInstall {}

impl PartialOrd for JavaInstall {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for JavaInstall {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.id.cmp(&other.id)
            .then(self.arch.cmp(&other.arch))
            .then(self.path.cmp(&other.path))
    }
}

impl std::fmt::Display for JavaInstall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({}) at {}", self.id, self.arch, self.path.display())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_java_install() {
        let install = JavaInstall::new(
            crate::java_version::JavaVersion::new("17.0.5".to_string()),
            "x86_64".to_string(),
            PathBuf::from("/usr/lib/jvm/java-17"),
        );
        
        assert_eq!(install.arch, "x86_64");
        assert!(install.is_64bit);
    }
}