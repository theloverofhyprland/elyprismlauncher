// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `HardwareInfo` namespace from `launcher/HardwareInfo.h/cpp`.
//! Uses `sysinfo` crate for cross-platform hardware detection.

use sysinfo::{System, CpuRefreshKind, MemoryRefreshKind, RefreshKind};

/// Get CPU info string. Mirrors `HardwareInfo::cpuInfo`.
pub fn cpu_info() -> String {
    let mut sys = System::new_with_specifics(
        RefreshKind::new()
            .with_cpu(CpuRefreshKind::everything())
    );
    sys.refresh_cpu();

    let cpus = sys.cpus();
    if cpus.is_empty() {
        return "Unknown CPU".to_string();
    }

    let cpu = &cpus[0];
    let brand = cpu.brand();
    let freq = cpu.frequency();
    let cores = sys.physical_core_count().unwrap_or(cpus.len());

    format!("{} @ {} MHz ({} cores)", brand, freq, cores)
}

/// Get total RAM in MiB. Mirrors `HardwareInfo::totalRamMiB`.
pub fn total_ram_mib() -> u64 {
    let mut sys = System::new_with_specifics(
        RefreshKind::new()
            .with_memory(MemoryRefreshKind::everything())
    );
    sys.refresh_memory();
    sys.total_memory() / 1024 / 1024
}

/// Get available RAM in MiB. Mirrors `HardwareInfo::availableRamMiB`.
pub fn available_ram_mib() -> u64 {
    let mut sys = System::new_with_specifics(
        RefreshKind::new()
            .with_memory(MemoryRefreshKind::everything())
    );
    sys.refresh_memory();
    sys.available_memory() / 1024 / 1024
}

/// Get GPU info list. Mirrors `HardwareInfo::gpuInfo`.
pub fn gpu_info() -> Vec<String> {
    // sysinfo doesn't provide GPU info directly
    // This would need platform-specific code or a GPU-specific crate
    vec!["GPU detection not implemented".to_string()]
}

/// macOS memory pressure level. Mirrors `MacOSHardwareInfo::MemoryPressureLevel`.
#[cfg(target_os = "macos")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MemoryPressureLevel {
    Normal = 1,
    Warning = 2,
    Critical = 4,
}

#[cfg(target_os = "macos")]
impl Default for MemoryPressureLevel {
    fn default() -> Self {
        MemoryPressureLevel::Normal
    }
}

/// Get memory pressure level (macOS only). Mirrors `MacOSHardwareInfo::memoryPressureLevel`.
#[cfg(target_os = "macos")]
pub fn memory_pressure_level() -> MemoryPressureLevel {
    use std::process::Command;

    let output = Command::new("memory_pressure")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok());

    if let Some(output) = output {
        if output.contains("critical") {
            return MemoryPressureLevel::Critical;
        } else if output.contains("warning") {
            return MemoryPressureLevel::Warning;
        }
    }
    MemoryPressureLevel::Normal
}

/// Get memory pressure level name (macOS only). Mirrors `MacOSHardwareInfo::memoryPressureLevelName`.
#[cfg(target_os = "macos")]
pub fn memory_pressure_level_name() -> String {
    match memory_pressure_level() {
        MemoryPressureLevel::Normal => "Normal".to_string(),
        MemoryPressureLevel::Warning => "Warning".to_string(),
        MemoryPressureLevel::Critical => "Critical".to_string(),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn memory_pressure_level_name() -> String {
    "N/A (not macOS)".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpu_info() {
        let info = cpu_info();
        assert!(!info.is_empty());
    }

    #[test]
    fn test_total_ram() {
        let ram = total_ram_mib();
        assert!(ram > 0);
    }

    #[test]
    fn test_available_ram() {
        let ram = available_ram_mib();
        assert!(ram > 0);
        assert!(ram <= total_ram_mib());
    }

    #[test]
    fn test_gpu_info() {
        let gpus = gpu_info();
        assert!(!gpus.is_empty());
    }
}