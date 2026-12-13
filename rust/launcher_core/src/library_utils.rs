// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `LibraryUtils` from `launcher/LibraryUtils.h/cpp`.
//! Finds MangoHud and shared libraries on Linux.

use std::env;
use std::path::{Path, PathBuf};

/// Find MangoHud library path. Mirrors `LibraryUtils::findMangoHud`.
pub fn find_mango_hud() -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        let vk_layer_paths = get_vk_layer_paths();
        let arch = get_cpu_architecture();

        for vk_layer in &vk_layer_paths {
            let manifest_names = [
                format!("MangoHud.{}.json", arch),
                "MangoHud.json".to_string(),
            ];

            for manifest_name in &manifest_names {
                let manifest_path = vk_layer.join(manifest_name);
                if manifest_path.exists() {
                    if let Ok(content) = std::fs::read_to_string(&manifest_path) {
                        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                            if let Some(layer) = json.get("layer") {
                                if let Some(library_name) = layer.get("library_path").and_then(|v| v.as_str()) {
                                    if Path::new(library_name).is_absolute() {
                                        return Some(PathBuf::from(library_name));
                                    }
                                    if let Some(found) = find_library(library_name) {
                                        return Some(found);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Find shared library path. Mirrors `LibraryUtils::find`.
pub fn find_library(lib_name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        // Use dlopen to find library path
        unsafe {
            let c_name = std::ffi::CString::new(lib_name).ok()?;
            let handle = libc::dlopen(c_name.as_ptr(), libc::RTLD_NOW);
            if handle.is_null() {
                return None;
            }

            let mut path: *mut libc::c_char = std::ptr::null_mut();
            if libc::dlinfo(handle, libc::RTLD_DI_ORIGIN, &mut path as *mut _ as *mut libc::c_void) == 0 {
                if !path.is_null() {
                    let origin = std::ffi::CStr::from_ptr(path).to_string_lossy().to_string();
                    let full_path = PathBuf::from(origin).join(lib_name);
                    libc::dlclose(handle);
                    return Some(full_path);
                }
            }
            libc::dlclose(handle);
        }
    }
    None
}

fn get_vk_layer_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    // VK_LAYER_PATH
    if let Ok(vk_layer_path) = env::var("VK_LAYER_PATH") {
        for p in vk_layer_path.split(':') {
            paths.push(PathBuf::from(p));
        }
    }

    // XDG_DATA_DIRS
    let xdg_data_dirs = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
    for dir in xdg_data_dirs.split(':') {
        paths.push(PathBuf::from(dir).join("vulkan/implicit_layer.d"));
    }

    // XDG_DATA_HOME
    let xdg_data_home = env::var("XDG_DATA_HOME").unwrap_or_else(|_| {
        env::var("HOME").map(|h| format!("{}/.local/share", h)).unwrap_or_default()
    });
    if !xdg_data_home.is_empty() {
        paths.push(PathBuf::from(xdg_data_home).join("vulkan/implicit_layer.d"));
    }

    // /etc
    paths.push(PathBuf::from("/etc"));

    // XDG_CONFIG_DIRS
    let xdg_config_dirs = env::var("XDG_CONFIG_DIRS").unwrap_or_else(|_| "/etc/xdg".to_string());
    for dir in xdg_config_dirs.split(':') {
        paths.push(PathBuf::from(dir).join("vulkan/implicit_layer.d"));
    }

    // XDG_CONFIG_HOME
    let xdg_config_home = env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| {
        env::var("HOME").map(|h| format!("{}/.config", h)).unwrap_or_default()
    });
    if !xdg_config_home.is_empty() {
        paths.push(PathBuf::from(xdg_config_home).join("vulkan/implicit_layer.d"));
    }

    paths
}

fn get_cpu_architecture() -> String {
    #[cfg(target_arch = "x86_64")]
    return "x86_64".to_string();
    #[cfg(target_arch = "aarch64")]
    return "aarch64".to_string();
    #[cfg(target_arch = "arm")]
    return "arm".to_string();
    #[cfg(target_arch = "riscv64")]
    return "riscv64".to_string();
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm", target_arch = "riscv64")))]
    return "unknown".to_string();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_cpu_architecture() {
        let arch = get_cpu_architecture();
        assert!(!arch.is_empty());
    }

    #[test]
    fn test_get_vk_layer_paths() {
        let paths = get_vk_layer_paths();
        // Should have at least some default paths
        assert!(!paths.is_empty());
    }
}