// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `MCEditTool` from `launcher/tools/MCEditTool.h`.
//! MCEdit world editor integration.

use crate::base_external_tool::{BaseExternalTool, BaseExternalToolTrait, BaseDetachedTool, BaseDetachedToolTrait, ToolFactory, DetachedToolFactory};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::process::Command;

/// MCEdit tool for world editing.
#[derive(Debug, Serialize, Deserialize)]
pub struct MCEditTool {
    base: BaseDetachedTool,
    mcedit_path: Option<PathBuf>,
    world_path: Option<PathBuf>,
}

impl MCEditTool {
    pub fn new(instance_id: String, settings_path: Option<PathBuf>) -> Self {
        Self {
            base: BaseDetachedTool::new(instance_id, settings_path),
            mcedit_path: Self::find_mcedit(),
            world_path: None,
        }
    }

    fn find_mcedit() -> Option<PathBuf> {
        let candidates = if cfg!(target_os = "windows") {
            vec![
                "C:\\Program Files\\MCEdit\\MCEdit.exe",
                "C:\\Program Files (x86)\\MCEdit\\MCEdit.exe",
            ]
        } else if cfg!(target_os = "macos") {
            vec![
                "/Applications/MCEdit.app/Contents/MacOS/MCEdit",
            ]
        } else {
            vec![
                "/usr/bin/mcedit",
                "/usr/local/bin/mcedit",
            ]
        };
        
        for path in candidates {
            let p = std::path::PathBuf::from(path);
            if p.exists() {
                return Some(p);
            }
        }
        
        which::which("mcedit").ok()
    }

    pub fn set_world_path(&mut self, path: PathBuf) {
        self.world_path = Some(path);
    }
}

#[async_trait]
impl BaseDetachedToolTrait for MCEditTool {
    async fn run(&self) -> crate::Result<()> {
        if let Some(mcedit) = &self.mcedit_path {
            let mut cmd = Command::new(mcedit);
            
            if let Some(world) = &self.world_path {
                cmd.arg(world);
            }
            
            cmd.spawn()?;
        }
        Ok(())
    }
}

impl BaseExternalToolTrait for MCEditTool {
    async fn run(&self) -> crate::Result<()> {
        self.base.run().await
    }
}

/// MCEdit factory.
pub struct MCEditFactory;

impl MCEditFactory {
    pub fn name(&self) -> &'static str {
        "MCEdit"
    }
}

impl ToolFactory for MCEditFactory {
    fn name(&self) -> &str {
        "MCEdit"
    }

    async fn create_tool(&self, instance_id: String) -> Box<dyn crate::base_external_tool::BaseExternalToolTrait> {
        Box::new(MCEditTool::new(instance_id, None))
    }

    async fn check(&self) -> crate::Result<()> {
        if MCEditTool::find_mcedit().is_some() {
            Ok(())
        } else {
            Err(crate::ely_launcher_core::exception::LauncherError::Other("MCEdit not found".into()))
        }
    }

    async fn check_path(&self, path: &std::path::Path) -> crate::Result<()> {
        if path.exists() && path.is_file() {
            Ok(())
        } else {
            Err(crate::ely_launcher_core::exception::LauncherError::Other("Invalid MCEdit path".into()))
        }
    }
}

impl DetachedToolFactory for MCEditFactory {
    async fn create_detached_tool(&self, instance_id: String) -> Box<dyn BaseDetachedToolTrait> {
        Box::new(MCEditTool::new(instance_id, None))
    }
}