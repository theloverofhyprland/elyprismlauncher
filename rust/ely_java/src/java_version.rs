// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JavaVersion` from `launcher/java/JavaVersion.h`.
//! Java version parsing and comparison.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Java version. Mirrors `JavaVersion`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JavaVersion {
    pub major: i32,
    pub minor: i32,
    pub security: i32,
    pub build: i32,
    pub name: String,
    pub prerelease: String,
    pub parseable: bool,
    pub string: String,
}

impl JavaVersion {
    pub fn new(version_str: String) -> Self {
        let mut v = Self {
            string: version_str.clone(),
            ..Default::default()
        };
        v.parse(&version_str);
        v
    }

    fn parse(&mut self, version_str: &str) {
        self.string = version_str.to_string();
        
        // Parse version like "17.0.5", "1.8.0_302", "11.0.12+7"
        let cleaned = version_str.replace('_', ".");
        let parts: Vec<&str> = cleaned.split(['.', '+', '-', '_']).collect();
        
        if parts.len() >= 2 {
            self.major = parts[0].parse().unwrap_or(0);
            self.minor = parts[1].parse().unwrap_or(0);
        }
        
        if parts.len() >= 3 {
            self.security = parts[2].parse().unwrap_or(0);
        }
        
        if parts.len() >= 4 {
            self.build = parts[3].parse().unwrap_or(0);
        }
        
        // Detect prerelease
        if version_str.contains('-') || version_str.contains("ea") || version_str.contains("early") {
            self.prerelease = "ea".to_string();
        }
        
        self.parseable = self.major > 0;
    }

    pub fn major(&self) -> i32 {
        self.major
    }

    pub fn minor(&self) -> i32 {
        self.minor
    }

    pub fn security(&self) -> i32 {
        self.security
    }

    pub fn build(&self) -> i32 {
        self.build
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_parseable(&self) -> bool {
        self.parseable
    }

    /// Check if this version requires PermGen (Java 8 and earlier).
    /// Mirrors `JavaVersion::requiresPermGen`.
    pub fn requires_perm_gen(&self) -> bool {
        // Java 8 (1.8) and earlier use PermGen
        self.major == 1 && self.minor <= 8
    }

    /// Check if this version defaults to UTF-8 (Java 18+).
    /// Mirrors `JavaVersion::defaultsToUtf8`.
    pub fn defaults_to_utf8(&self) -> bool {
        self.major >= 18
    }

    /// Check if this version is modular (Java 9+).
    /// Mirrors `JavaVersion::isModular`.
    pub fn is_modular(&self) -> bool {
        self.major >= 9
    }

    pub fn to_string(&self) -> String {
        if self.string.is_empty() {
            format!("{}.{}.{}", self.major, self.minor, self.security)
        } else {
            self.string.clone()
        }
    }
}

impl PartialEq for JavaVersion {
    fn eq(&self, other: &Self) -> bool {
        self.major == other.major && self.minor == other.minor && self.security == other.security
    }
}

impl Eq for JavaVersion {}

impl PartialOrd for JavaVersion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for JavaVersion {
    fn cmp(&self, other: &Self) -> Ordering {
        self.major.cmp(&other.major)
            .then(self.minor.cmp(&other.minor))
            .then(self.security.cmp(&other.security))
            .then(self.build.cmp(&other.build))
    }
}

impl std::fmt::Display for JavaVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_java_version_parsing() {
        let v = JavaVersion::new("17.0.5".to_string());
        assert_eq!(v.major(), 17);
        assert_eq!(v.minor(), 0);
        assert_eq!(v.security(), 5);
    }

    #[test]
    fn test_java_version_1_8() {
        let v = JavaVersion::new("1.8.0_302".to_string());
        assert_eq!(v.major(), 1);
        assert_eq!(v.minor(), 8);
        assert_eq!(v.security(), 0);
    }

    #[test]
    fn test_requires_permgen() {
        let v8 = JavaVersion::new("1.8.0_302".to_string());
        assert!(v8.requires_perm_gen());
        
        let v11 = JavaVersion::new("11.0.12".to_string());
        assert!(!v11.requires_perm_gen());
    }

    #[test]
    fn test_is_modular() {
        let v8 = JavaVersion::new("1.8.0_302".to_string());
        assert!(!v8.is_modular());
        
        let v9 = JavaVersion::new("9.0.1".to_string());
        assert!(v9.is_modular());
    }

    #[test]
    fn test_defaults_to_utf8() {
        let v17 = JavaVersion::new("17.0.5".to_string());
        assert!(!v17.defaults_to_utf8());
        
        let v18 = JavaVersion::new("18.0.1".to_string());
        assert!(v18.defaults_to_utf8());
    }
}