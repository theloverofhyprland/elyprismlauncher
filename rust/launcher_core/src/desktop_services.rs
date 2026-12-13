// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `DesktopServices` - platform-specific, Phase 3.

use std::path::PathBuf;

pub fn open_url(_url: &str) -> crate::Result<()> {
    Ok(())
}

pub fn open_folder(_path: &PathBuf) -> crate::Result<()> {
    Ok(())
}

pub fn create_shortcut(_destination: &PathBuf, _target: &PathBuf, _args: &[&str], _name: &str, _icon: &str) -> crate::Result<PathBuf> {
    Err(crate::exception::LauncherError::Other("Not implemented".into()))
}