// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `RuntimeContext` from `launcher/RuntimeContext.h`.
//! Handles Java architecture mapping and classifier matching.

use serde::{Deserialize, Serialize};
use crate::sys_info;

/// Runtime context for Java execution. Mirrors `RuntimeContext`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuntimeContext {
    pub java_architecture: String,
    pub java_real_architecture: String,
    pub system: String,
}

impl RuntimeContext {
    pub fn new() -> Self {
        Self {
            system: sys_info::current_system().to_string(),
            ..Default::default()
        }
    }

    /// Map Java real architecture to standard names. Mirrors `mappedJavaRealArchitecture`.
    pub fn mapped_java_real_architecture(&self) -> String {
        match self.java_real_architecture.as_str() {
            "amd64" => "x86_64".to_string(),
            "i386" | "i686" => "x86".to_string(),
            "aarch64" => "arm64".to_string(),
            "arm" | "armhf" => "arm32".to_string(),
            _ => self.java_real_architecture.clone(),
        }
    }

    /// Update from instance settings. Mirrors `updateFromInstanceSettings`.
    pub fn update_from_settings(&mut self, java_arch: String, java_real_arch: String) {
        self.java_architecture = java_arch;
        self.java_real_architecture = java_real_arch;
    }

    /// Get classifier string. Mirrors `getClassifier`.
    pub fn get_classifier(&self) -> String {
        format!("{}-{}", self.system, self.mapped_java_real_architecture())
    }

    /// Check if architecture is legacy (x86_64 or x86). Mirrors `isLegacyArch`.
    pub fn is_legacy_arch(&self) -> bool {
        let mapped = self.mapped_java_real_architecture();
        mapped == "x86_64" || mapped == "x86"
    }

    /// Check if classifier matches target. Mirrors `classifierMatches`.
    pub fn classifier_matches(&self, target: &str) -> bool {
        let classifier = self.get_classifier();
        // Try precise match "[os]-[arch]"
        if target == classifier {
            return true;
        }
        // Try imprecise match on legacy architectures "[os]"
        if self.is_legacy_arch() && target == self.system {
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mapped_architecture() {
        let mut ctx = RuntimeContext::new();
        ctx.java_real_architecture = "amd64".to_string();
        assert_eq!(ctx.mapped_java_real_architecture(), "x86_64");

        ctx.java_real_architecture = "i386".to_string();
        assert_eq!(ctx.mapped_java_real_architecture(), "x86");

        ctx.java_real_architecture = "aarch64".to_string();
        assert_eq!(ctx.mapped_java_real_architecture(), "arm64");

        ctx.java_real_architecture = "armhf".to_string();
        assert_eq!(ctx.mapped_java_real_architecture(), "arm32");
    }

    #[test]
    fn test_classifier() {
        let mut ctx = RuntimeContext::new();
        ctx.system = "linux".to_string();
        ctx.java_real_architecture = "x86_64".to_string();
        assert_eq!(ctx.get_classifier(), "linux-x86_64");
    }

    #[test]
    fn test_is_legacy_arch() {
        let mut ctx = RuntimeContext::new();
        ctx.java_real_architecture = "x86_64".to_string();
        assert!(ctx.is_legacy_arch());

        ctx.java_real_architecture = "arm64".to_string();
        assert!(!ctx.is_legacy_arch());
    }

    #[test]
    fn test_classifier_matches() {
        let mut ctx = RuntimeContext::new();
        ctx.system = "linux".to_string();
        ctx.java_real_architecture = "x86_64".to_string();

        assert!(ctx.classifier_matches("linux-x86_64"));
        assert!(ctx.classifier_matches("linux")); // legacy arch matches system only
        assert!(!ctx.classifier_matches("windows-x86_64"));

        ctx.java_real_architecture = "arm64".to_string();
        assert!(ctx.classifier_matches("linux-arm64"));
        assert!(!ctx.classifier_matches("linux")); // non-legacy doesn't match system only
    }
}