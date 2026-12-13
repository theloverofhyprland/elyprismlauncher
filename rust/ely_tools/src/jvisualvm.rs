// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JVisualVMFactory` from `launcher/tools/JVisualVM.h`.
//! VisualVM profiler integration.

use crate::base_profiler::{BaseProfiler, BaseProfilerTrait, ProfilerFactory};
use crate::base_external_tool::{BaseExternalTool, BaseExternalToolTrait, ToolFactory};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::process::Command;

/// VisualVM profiler. Mirrors JVisualVM profiler.
#[derive(Debug, Serialize, Deserialize)]
pub struct JVisualVMProfiler {
    base: BaseProfiler,
    visualvm_path: Option<PathBuf>,
}

impl JVisualVMProfiler {
    pub fn new(instance_id: String, settings_path: Option<PathBuf>) -> Self {
        Self {
            base: BaseProfiler::new(instance_id, settings_path),
            visualvm_path: Self::find_visualvm(),
        }
    }

    fn find_visualvm() -> Option<PathBuf> {
        // Check common locations
        let candidates = if cfg!(target_os = "windows") {
            vec![
                "C:\\Program Files\\VisualVM\\bin\\visualvm.exe",
                "C:\\Program Files (x86)\\VisualVM\\bin\\visualvm.exe",
            ]
        } else if cfg!(target_os = "macos") {
            vec![
                "/Applications/VisualVM.app/Contents/MacOS/visualvm",
                "/usr/local/visualvm/bin/visualvm",
            ]
        } else {
            vec![
                "/usr/bin/visualvm",
                "/usr/local/bin/visualvm",
                "/opt/visualvm/bin/visualvm",
            ]
        };
        
        for path in candidates {
            let p = std::path::PathBuf::from(path);
            if p.exists() {
                return Some(p);
            }
        }
        
        // Try which
        which::which("visualvm").ok()
    }
}

#[async_trait]
impl BaseProfilerTrait for JVisualVMProfiler {
    async fn begin_profiling(&mut self, launch_task_id: &str) -> crate::Result<()> {
        if let Some(path) = &self.visualvm_path {
            // VisualVM attaches to running JVM via JMX
            // Would need to configure JMX on the Minecraft process
            let _ = Command::new(path)
                .arg("--openjmx")
                .arg(launch_task_id)
                .spawn()?;
        }
        Ok(())
    }

    async fn abort_profiling(&mut self) -> crate::Result<()> {
        self.base.abort_profiling_impl().await
    }
}

impl BaseExternalToolTrait for JVisualVMProfiler {
    async fn run(&self) -> crate::Result<()> {
        Ok(())
    }
}

/// VisualVM factory. Mirrors `JVisualVMFactory`.
pub struct JVisualVMFactory;

impl JVisualVMFactory {
    pub fn name(&self) -> &'static str {
        "VisualVM"
    }
}

impl ToolFactory for JVisualVMFactory {
    fn name(&self) -> &str {
        "VisualVM"
    }

    async fn create_tool(&self, instance_id: String) -> Box<dyn crate::base_external_tool::BaseExternalToolTrait> {
        Box::new(JVisualVMProfiler::new(instance_id, None))
    }

    async fn check(&self) -> crate::Result<()> {
        if Self::find_visualvm().is_some() {
            Ok(())
        } else {
            Err(crate::ely_launcher_core::exception::LauncherError::Other("VisualVM not found".into()))
        }
    }

    async fn check_path(&self, path: &std::path::Path) -> crate::Result<()> {
        if path.exists() && path.is_file() {
            Ok(())
        } else {
            Err(crate::ely_launcher_core::exception::LauncherError::Other("Invalid VisualVM path".into()))
        }
    }
}

impl ProfilerFactory for JVisualVMFactory {
    fn create_profiler(&self, instance_id: String) -> Box<dyn BaseProfilerTrait> {
        Box::new(JVisualVMProfiler::new(instance_id, None))
    }
}