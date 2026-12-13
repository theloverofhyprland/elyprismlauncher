// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JavaUtils` from `launcher/java/JavaUtils.h`.
//! Utilities for finding and managing Java installations.

use crate::java_install::JavaInstall;
use crate::java_install_list::JavaInstallList;
use crate::java_version::JavaVersion;
use std::path::{Path, PathBuf};
use std::env;
use which::which;
use tokio::process::Command;

/// Java utilities. Mirrors `JavaUtils`.
pub struct JavaUtils;

impl JavaUtils {
    /// Get default Java installation.
    /// Mirrors `JavaUtils::GetDefaultJava`.
    pub async fn get_default_java() -> Option<JavaInstall> {
        // Try which java first
        if let Ok(path) = which("java") {
            let parent = path.parent().and_then(|p| p.parent());
            if let Some(java_home) = parent {
                return Some(JavaInstall::from_path(java_home.to_path_buf()));
            }
        }

        // Try JAVA_HOME
        if let Ok(java_home) = env::var("JAVA_HOME") {
            return Some(JavaInstall::from_path(PathBuf::from(java_home)));
        }

        // Try common locations
        for path in Self::common_java_paths() {
            if path.exists() {
                return Some(JavaInstall::from_path(path));
            }
        }

        None
    }

    /// Find all Java paths.
    /// Mirrors `JavaUtils::FindJavaPaths`.
    pub fn find_java_paths() -> Vec<PathBuf> {
        let mut paths = Vec::new();
        
        // From which
        if let Ok(path) = which("java") {
            if let Some(parent) = path.parent().and_then(|p| p.parent()) {
                paths.push(parent.to_path_buf());
            }
        }
        
        // From JAVA_HOME
        if let Ok(java_home) = env::var("JAVA_HOME") {
            paths.push(PathBuf::from(java_home));
        }
        
        // Common locations
        paths.extend(Self::common_java_paths());
        
        // Deduplicate
        paths.sort();
        paths.dedup();
        
        paths.into_iter().filter(|p| p.exists()).collect()
    }

    /// Get Minecraft Java bundle path.
    /// Mirrors `JavaUtils::getMinecraftJavaBundle`.
    pub fn get_minecraft_java_bundle() -> Vec<String> {
        vec![
            "-Xmx2G".to_string(),
            "-XX:+UseG1GC".to_string(),
            "-XX:+ParallelRefProcEnabled".to_string(),
            "-XX:MaxGCPauseMillis=200".to_string(),
        ]
    }

    /// Get Prism Java bundle path.
    /// Mirrors `JavaUtils::getPrismJavaBundle`.
    pub fn get_prism_java_bundle() -> Vec<String> {
        vec![
            "-Xmx2G".to_string(),
            "-XX:+UseG1GC".to_string(),
        ]
    }

    /// Clean environment for Java process.
    /// Mirrors `JavaUtils::CleanEnviroment`.
    pub fn clean_environment() -> std::collections::HashMap<String, String> {
        let mut env = std::collections::HashMap::new();
        // Only keep essential vars
        for (k, v) in env::vars() {
            if k.starts_with("PATH") || k.starts_with("HOME") || k.starts_with("USER") 
                || k.starts_with("JAVA") || k.starts_with("LANG") || k.starts_with("LC_") {
                env.insert(k, v);
            }
        }
        env
    }

    /// Strip variable entries from string.
    /// Mirrors `JavaUtils::stripVariableEntries`.
    pub fn strip_variable_entries(name: &str, target: &str, remove: &str) -> String {
        target.replace(remove, "").replace(name, "")
    }

    /// Create JavaInstall from path.
    /// Mirrors `JavaUtils::MakeJavaPtr`.
    pub fn make_java_ptr(path: PathBuf, id: Option<String>, arch: Option<String>) -> JavaInstall {
        let id = id.unwrap_or_else(|| "unknown".to_string());
        let arch = arch.unwrap_or_else(|| {
            if cfg!(target_arch = "x86_64") { "x86_64".to_string() } else { "x86".to_string() }
        });
        
        let version = JavaVersion::new(id);
        JavaInstall::new(version, arch, path)
    }

    /// Get Java check path (for JavaChecker).
    /// Mirrors `JavaUtils::getJavaCheckPath`.
    pub fn get_java_check_path() -> String {
        // Path to JavaChecker helper
        if cfg!(windows) {
            "JavaCheck.exe".to_string()
        } else {
            "JavaCheck".to_string()
        }
    }

    /// Java executable name.
    pub fn java_executable() -> &'static str {
        if cfg!(windows) { "java.exe" } else { "java" }
    }

    fn common_java_paths() -> Vec<PathBuf> {
        let mut paths = Vec::new();
        
        // Linux
        if cfg!(target_os = "linux") {
            paths.extend([
                "/usr/lib/jvm/default-java",
                "/usr/lib/jvm/java-17-openjdk",
                "/usr/lib/jvm/java-11-openjdk",
                "/usr/lib/jvm/java-8-openjdk",
                "/usr/java/default",
                "/usr/java/latest",
            ].into_iter().map(PathBuf::from));
        }
        
        // macOS
        if cfg!(target_os = "macos") {
            paths.extend([
                "/Library/Java/JavaVirtualMachines/jdk-17.jdk/Contents/Home",
                "/Library/Java/JavaVirtualMachines/jdk-11.jdk/Contents/Home",
                "/System/Library/Java/JavaVirtualMachines/1.6.0.jdk/Contents/Home",
            ].into_iter().map(PathBuf::from));
            
            // Check /Library/Java/JavaVirtualMachines/ for multiple JDKs
            if let Ok(entries) = std::fs::read_dir("/Library/Java/JavaVirtualMachines") {
                for entry in entries.flatten() {
                    let home = entry.path().join("Contents/Home");
                    if home.exists() {
                        paths.push(home);
                    }
                }
            }
        }
        
        // Windows
        if cfg!(target_os = "windows") {
            if let Ok(program_files) = env::var("ProgramFiles") {
                paths.push(PathBuf::from(program_files).join("Java"));
            }
            if let Ok(program_files_x86) = env::var("ProgramFiles(x86)") {
                paths.push(PathBuf::from(program_files_x86).join("Java"));
            }
            paths.extend([
                "C:\\Program Files\\Java",
                "C:\\Program Files (x86)\\Java",
            ].into_iter().map(PathBuf::from));
        }
        
        paths
    }

    /// Find Java from Windows registry.
    /// Mirrors `JavaUtils::FindJavaFromRegistryKey`.
    #[cfg(target_os = "windows")]
    pub fn find_java_from_registry() -> Vec<JavaInstall> {
        // Would use winreg crate to read registry
        Vec::new()
    }
}