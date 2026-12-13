// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `SysInfo` namespace from `launcher/SysInfo.h/cpp`.
//! Uses `sysinfo` crate for hardware detection.

use std::env;
use sysinfo::System;

/// Returns the current system identifier. Mirrors `SysInfo::currentSystem`.
pub fn current_system() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "freebsd") {
        "freebsd"
    } else if cfg!(target_os = "openbsd") {
        "openbsd"
    } else {
        "unknown"
    }
}

/// Returns the CPU architecture. Mirrors `SysInfo::useQTForArch`.
pub fn use_qt_for_arch() -> String {
    #[cfg(target_os = "macos")]
    {
        if cfg!(target_arch = "x86_64") {
            // Check if running under Rosetta
            if rosetta_detect() {
                return "arm64".to_string();
            }
            return "x86_64".to_string();
        }
        if cfg!(target_arch = "aarch64") {
            return "arm64".to_string();
        }
    }
    // For other platforms, use std::env or sysinfo
    env::consts::ARCH.to_string()
}

/// Detect Rosetta 2 translation on macOS. Mirrors `rosettaDetect`.
#[cfg(target_os = "macos")]
fn rosetta_detect() -> bool {
    use std::process::Command;
    Command::new("sysctl")
        .args(["-n", "sysctl.proc_translated"])
        .output()
        .map(|out| out.stdout.trim() == b"1")
        .unwrap_or(false)
}

#[cfg(not(target_os = "macos"))]
fn rosetta_detect() -> bool {
    false
}

/// Get default max JVM memory in MiB. Mirrors `SysInfo::defaultMaxJvmMem`.
pub fn default_max_jvm_mem() -> i32 {
    let mut sys = System::new_all();
    sys.refresh_memory();
    let total_mib = (sys.total_memory() / 1024 / 1024) as i32;
    std::cmp::min(total_mib / 1.5, 6144.0) as i32
}

/// Get supported Java architecture string. Mirrors `SysInfo::getSupportedJavaArchitecture`.
pub fn get_supported_java_architecture() -> String {
    let sys = current_system();
    let arch = use_qt_for_arch();

    match sys {
        "windows" => {
            match arch.as_str() {
                "x86_64" => "windows-x64".to_string(),
                "i386" | "x86" => "windows-x86".to_string(),
                _ => format!("windows-{}", arch),
            }
        }
        "osx" => {
            if arch == "arm64" {
                "mac-os-arm64".to_string()
            } else if arch.contains("64") {
                "mac-os-x64".to_string()
            } else if arch.contains("86") {
                "mac-os-x86".to_string()
            } else {
                format!("mac-os-{}", arch)
            }
        }
        "linux" => {
            if arch == "x86_64" {
                "linux-x64".to_string()
            } else if arch == "i386" || arch == "x86" {
                "linux-x86".to_string()
            } else {
                format!("linux-{}", arch)
            }
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_current_system() {
        let sys = current_system();
        assert!(!sys.is_empty());
        assert_ne!(sys, "unknown");
    }

    #[test]
    fn test_get_supported_java_architecture() {
        let arch = get_supported_java_architecture();
        assert!(!arch.is_empty());
        assert!(arch.contains('-'));
    }

    #[test]
    fn test_default_max_jvm_mem() {
        let mem = default_max_jvm_mem();
        assert!(mem > 0);
        assert!(mem <= 6144);
    }
}