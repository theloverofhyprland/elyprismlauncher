// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JavaChecker` from `launcher/java/JavaChecker.h`.
//! Checks Java installation validity and extracts version info.

use crate::java_install::JavaInstall;
use crate::java_version::JavaVersion;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::process::Command;

/// Java check result validity. Mirrors `JavaChecker::Result::Validity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum JavaValidity {
    Valid = 0,
    Invalid = 1,
    NotFound = 2,
}

/// Java check result. Mirrors `JavaChecker::Result`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JavaCheckResult {
    pub validity: JavaValidity,
    pub real_platform: String,
    pub java_version: JavaVersion,
    pub java_vendor: String,
    pub error_log: String,
    pub requires_perm_gen: bool,
}

impl JavaCheckResult {
    pub fn is_valid(&self) -> bool {
        self.validity == JavaValidity::Valid
    }
}

/// Java checker. Mirrors `JavaChecker`.
pub struct JavaChecker {
    java_path: PathBuf,
    args: String,
    max_mem: i32,
    min_mem: i32,
    perm_gen: i32,
}

impl JavaChecker {
    pub fn new(java_path: PathBuf, args: String, max_mem: i32, min_mem: i32, perm_gen: i32, _: i32) -> Self {
        Self {
            java_path,
            args,
            max_mem,
            min_mem,
            perm_gen,
        }
    }

    /// Check Java installation.
    /// Mirrors `JavaChecker::start` -> `checkFinished`.
    pub async fn check(&self) -> JavaCheckResult {
        let java_exe = self.java_path.join(if cfg!(windows) { "java.exe" } else { "java" });
        
        // Build command: java -version
        let mut cmd = Command::new(&java_exe);
        cmd.arg("-version");
        
        let output = cmd.output().await;
        
        match output {
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr);
                let stdout = String::from_utf8_lossy(&out.stdout);
                let combined = format!("{}\n{}", stdout, stderr);
                
                // Parse version from output
                let version = Self::parse_version(&combined);
                let vendor = Self::parse_vendor(&combined);
                let platform = Self::parse_platform(&combined);
                let requires_perm_gen = version.requires_perm_gen();
                
                let validity = if version.is_parseable() {
                    JavaValidity::Valid
                } else {
                    JavaValidity::Invalid
                };
                
                JavaCheckResult {
                    validity,
                    real_platform: platform,
                    java_version: version,
                    java_vendor: vendor,
                    error_log: if validity == JavaValidity::Valid { String::new() } else { combined },
                    requires_perm_gen,
                }
            }
            Err(e) => {
                JavaCheckResult {
                    validity: JavaValidity::NotFound,
                    real_platform: String::new(),
                    java_version: JavaVersion::default(),
                    java_vendor: String::new(),
                    error_log: e.to_string(),
                    requires_perm_gen: false,
                }
            }
        }
    }

    fn parse_version(output: &str) -> JavaVersion {
        // Parse "openjdk version "17.0.5" 2022-10-18"
        // or "java version "1.8.0_302""
        for line in output.lines() {
            if line.contains("version") {
                if let Some(start) = line.find('"') {
                    if let Some(end) = line[start+1..].find('"') {
                        let version_str = &line[start+1..start+1+end];
                        return crate::java_version::JavaVersion::new(version_str.to_string());
                    }
                }
            }
        }
        JavaVersion::default()
    }

    fn parse_vendor(output: &str) -> String {
        for line in output.lines() {
            if line.to_lowercase().contains("vendor") || line.to_lowercase().contains("runtime") {
                return line.trim().to_string();
            }
        }
        "Unknown".to_string()
    }

    fn parse_platform(output: &str) -> String {
        // Extract platform info
        for line in output.lines() {
            if line.to_lowercase().contains("vm") || line.to_lowercase().contains("runtime") {
                return line.trim().to_string();
            }
        }
        std::env::consts::OS.to_string()
    }
}