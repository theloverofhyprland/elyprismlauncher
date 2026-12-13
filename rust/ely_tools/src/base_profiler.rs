// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `BaseProfiler` from `launcher/tools/BaseProfiler.h`.
//! Base profiler class for Java profiling tools.

use crate::base_external_tool::{BaseExternalTool, BaseExternalToolTrait, ToolFactory};
use crate::ely_launcher_core::BaseInstanceData;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tokio::process::Child;

/// Base profiler. Mirrors `BaseProfiler`.
#[derive(Debug, Serialize, Deserialize)]
pub struct BaseProfiler {
    base: BaseExternalTool,
    profiler_process: Option<Child>,
}

impl BaseProfiler {
    pub fn new(instance_id: String, settings_path: Option<PathBuf>) -> Self {
        Self {
            base: BaseExternalTool::new(instance_id, settings_path),
            profiler_process: None,
        }
    }

    /// Begin profiling a launch task. Mirrors `beginProfiling`.
    pub async fn begin_profiling(&mut self, _launch_task_id: &str) -> crate::Result<()> {
        self.begin_profiling_impl().await
    }

    /// Abort profiling. Mirrors `abortProfiling`.
    pub async fn abort_profiling(&mut self) -> crate::Result<()> {
        self.abort_profiling_impl().await
    }

    /// Implementation to be overridden.
    pub async fn begin_profiling_impl(&mut self) -> crate::Result<()> {
        Ok(())
    }

    /// Implementation to be overridden.
    pub async fn abort_profiling_impl(&mut self) -> crate::Result<()> {
        if let Some(mut child) = self.profiler_process.take() {
            let _ = child.kill().await;
        }
        Ok(())
    }
}

/// Profiler factory trait. Mirrors `BaseProfilerFactory`.
pub trait ProfilerFactory: crate::base_external_tool::ToolFactory {
    fn create_profiler(&self, instance_id: String) -> Box<dyn BaseProfilerTrait>;
}

/// Profiler trait.
#[async_trait]
pub trait BaseProfilerTrait: crate::base_external_tool::BaseExternalToolTrait {
    async fn begin_profiling(&mut self, launch_task_id: &str) -> crate::Result<()>;
    async fn abort_profiling(&mut self) -> crate::Result<()>;
}