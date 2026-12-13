// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `GenericProfiler` from `launcher/tools/GenericProfiler.h`.
//! Generic profiler using JVM attach API.

use crate::base_profiler::{BaseProfiler, BaseProfilerTrait, ProfilerFactory};
use crate::base_external_tool::{BaseExternalTool, BaseExternalToolTrait, ToolFactory};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::process::Command;

/// Generic profiler using JVM tools (jcmd, jstack, etc.).
#[derive(Debug, Serialize, Deserialize)]
pub struct GenericProfiler {
    base: BaseProfiler,
    jcmd_path: Option<PathBuf>,
    output_dir: PathBuf,
}

impl GenericProfiler {
    pub fn new(instance_id: String, settings_path: Option<PathBuf>) -> Self {
        Self {
            base: BaseProfiler::new(instance_id, settings_path),
            jcmd_path: Self::find_jcmd(),
            output_dir: std::env::temp_dir().join("minecraft_profiling"),
        }
    }

    fn find_jcmd() -> Option<PathBuf> {
        // jcmd comes with JDK
        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let jcmd = PathBuf::from(java_home).join("bin").join(if cfg!(windows) { "jcmd.exe" } else { "jcmd" });
            if jcmd.exists() {
                return Some(jcmd);
            }
        }
        
        which::which("jcmd").ok()
    }
}

#[async_trait]
impl BaseProfilerTrait for GenericProfiler {
    async fn begin_profiling(&mut self, launch_task_id: &str) -> crate::Result<()> {
        if let Some(jcmd) = &self.jcmd_path {
            // Create output directory
            tokio::fs::create_dir_all(&self.output_dir).await?;
            
            // Generate heap dump
            let heap_dump = self.output_dir.join(format!("heap_{}.hprof", launch_task_id));
            let _ = Command::new(jcmd)
                .args([launch_task_id, "GC.heap_dump", heap_dump.to_str().unwrap()])
                .spawn()?;
            
            // Generate thread dump
            let thread_dump = self.output_dir.join(format!("threads_{}.txt", launch_task_id));
            let _ = Command::new(jcmd)
                .args([launch_task_id, "Thread.print", "-l"])
                .stdout(thread_dump)
                .spawn()?;
            
            // Start JFR recording
            let jfr_file = self.output_dir.join(format!("profile_{}.jfr", launch_task_id));
            let _ = Command::new(jcmd)
                .args([launch_task_id, "JFR.start", "name=mc_profile", format!("filename={}", jfr_file.display()), "settings=profile"])
                .spawn()?;
        }
        Ok(())
    }

    async fn abort_profiling(&mut self) -> crate::Result<()> {
        if let Some(jcmd) = &self.jcmd_path {
            // Stop JFR recording
            let _ = Command::new(jcmd)
                .args(["JFR.stop", "name=mc_profile"])
                .spawn()?;
        }
        self.base.abort_profiling_impl().await
    }
}

impl BaseExternalToolTrait for GenericProfiler {
    async fn run(&self) -> crate::Result<()> {
        Ok(())
    }
}

/// Generic profiler factory.
pub struct GenericProfilerFactory;

impl GenericProfilerFactory {
    pub fn name(&self) -> &'static str {
        "Generic (JVM Tools)"
    }
}

impl ToolFactory for GenericProfilerFactory {
    fn name(&self) -> &str {
        "Generic (JVM Tools)"
    }

    async fn create_tool(&self, instance_id: String) -> Box<dyn crate::base_external_tool::BaseExternalToolTrait> {
        Box::new(GenericProfiler::new(instance_id, None))
    }

    async fn check(&self) -> crate::Result<()> {
        if GenericProfiler::find_jcmd().is_some() {
            Ok(())
        } else {
            Err(crate::ely_launcher_core::exception::LauncherError::Other("jcmd not found (requires JDK)".into()))
        }
    }

    async fn check_path(&self, path: &std::path::Path) -> crate::Result<()> {
        if path.exists() && path.is_file() {
            Ok(())
        } else {
            Err(crate::ely_launcher_core::exception::LauncherError::Other("Invalid jcmd path".into()))
        }
    }
}

impl ProfilerFactory for GenericProfilerFactory {
    fn create_profiler(&self, instance_id: String) -> Box<dyn BaseProfilerTrait> {
        Box::new(GenericProfiler::new(instance_id, None))
    }
}