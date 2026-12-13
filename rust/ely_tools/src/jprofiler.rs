// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JProfiler` from `launcher/tools/JProfiler.h`.
//! JProfiler integration.

use crate::base_profiler::{BaseProfiler, BaseProfilerTrait, ProfilerFactory};
use crate::base_external_tool::{BaseExternalTool, BaseExternalToolTrait, ToolFactory};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::process::Command;

/// JProfiler profiler.
#[derive(Debug, Serialize, Deserialize)]
pub struct JProfilerProfiler {
    base: BaseProfiler,
    jprofiler_path: Option<PathBuf>,
}

impl JProfilerProfiler {
    pub fn new(instance_id: String, settings_path: Option<PathBuf>) -> Self {
        Self {
            base: BaseProfiler::new(instance_id, settings_path),
            jprofiler_path: Self::find_jprofiler(),
        }
    }

    fn find_jprofiler() -> Option<PathBuf> {
        let candidates = if cfg!(target_os = "windows") {
            vec![
                "C:\\Program Files\\JProfiler\\bin\\jprofiler.exe",
                "C:\\Program Files (x86)\\JProfiler\\bin\\jprofiler.exe",
            ]
        } else if cfg!(target_os = "macos") {
            vec![
                "/Applications/JProfiler.app/Contents/MacOS/jprofiler",
                "/usr/local/jprofiler/bin/jprofiler",
            ]
        } else {
            vec![
                "/usr/bin/jprofiler",
                "/usr/local/bin/jprofiler",
                "/opt/jprofiler/bin/jprofiler",
            ]
        };
        
        for path in candidates {
            let p = std::path::PathBuf::from(path);
            if p.exists() {
                return Some(p);
            }
        }
        
        which::which("jprofiler").ok()
    }
}

#[async_trait]
impl BaseProfilerTrait for JProfilerProfiler {
    async fn begin_profiling(&mut self, launch_task_id: &str) -> crate::Result<()> {
        if let Some(path) = &self.jprofiler_path {
            // JProfiler can attach via command line
            let _ = Command::new(path)
                .arg("--attach")
                .arg(launch_task_id)
                .spawn()?;
        }
        Ok(())
    }

    async fn abort_profiling(&mut self) -> crate::Result<()> {
        self.base.abort_profiling_impl().await
    }
}

impl BaseExternalToolTrait for JProfilerProfiler {
    async fn run(&self) -> crate::Result<()> {
        Ok(())
    }
}

/// JProfiler factory.
pub struct JProfilerFactory;

impl JProfilerFactory {
    pub fn name(&self) -> &'static str {
        "JProfiler"
    }
}

impl ToolFactory for JProfilerFactory {
    fn name(&self) -> &str {
        "JProfiler"
    }

    async fn create_tool(&self, instance_id: String) -> Box<dyn crate::base_external_tool::BaseExternalToolTrait> {
        Box::new(JProfilerProfiler::new(instance_id, None))
    }

    async fn check(&self) -> crate::Result<()> {
        if Self::find_jprofiler().is_some() {
            Ok(())
        } else {
            Err(crate::ely_launcher_core::exception::LauncherError::Other("JProfiler not found".into()))
        }
    }

    async fn check_path(&self, path: &std::path::Path) -> crate::Result<()> {
        if path.exists() && path.is_file() {
            Ok(())
        } else {
            Err(crate::ely_launcher_core::exception::LauncherError::Other("Invalid JProfiler path".into()))
        }
    }
}

impl ProfilerFactory for JProfilerFactory {
    fn create_profiler(&self, instance_id: String) -> Box<dyn BaseProfilerTrait> {
        Box::new(JProfilerProfiler::new(instance_id, None))
    }
}