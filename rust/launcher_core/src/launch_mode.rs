// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

/// Mirrors `LaunchMode` enum from `launcher/LaunchMode.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum LaunchMode {
    Normal = 0,
    Offline = 1,
    Demo = 2,
}

impl Default for LaunchMode {
    fn default() -> Self {
        LaunchMode::Normal
    }
}

impl std::fmt::Display for LaunchMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LaunchMode::Normal => write!(f, "Normal"),
            LaunchMode::Offline => write!(f, "Offline"),
            LaunchMode::Demo => write!(f, "Demo"),
        }
    }
}

impl std::str::FromStr for LaunchMode {
    type Err = crate::exception::LauncherError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "normal" => Ok(LaunchMode::Normal),
            "offline" => Ok(LaunchMode::Offline),
            "demo" => Ok(LaunchMode::Demo),
            _ => Err(crate::exception::LauncherError::Parse(format!("Unknown LaunchMode: {}", s))),
        }
    }
}