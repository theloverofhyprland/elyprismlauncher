// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `BaseExternalTool` and `BaseDetachedTool` from `launcher/tools/BaseExternalTool.h`.
//! Base classes for external tools.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::ely_launcher_core::{BaseInstanceData, SettingsObject};

/// Base external tool. Mirrors `BaseExternalTool`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseExternalTool {
    pub instance_id: String,
    pub settings_path: Option<PathBuf>,
}

impl BaseExternalTool {
    pub fn new(instance_id: String, settings_path: Option<PathBuf>) -> Self {
        Self {
            instance_id,
            settings_path,
        }
    }
}

/// Base detached tool. Mirrors `BaseDetachedTool`.
pub struct BaseDetachedTool {
    base: BaseExternalTool,
}

impl BaseDetachedTool {
    pub fn new(instance_id: String, settings_path: Option<PathBuf>) -> Self {
        Self {
            base: BaseExternalTool::new(instance_id, settings_path),
        }
    }

    /// Run the detached tool. Mirrors `run()`.
    pub async fn run(&self) -> crate::Result<()> {
        self.run_impl().await
    }

    /// Implementation to be overridden.
    pub async fn run_impl(&self) -> crate::Result<()> {
        Ok(())
    }
}

/// Tool factory trait. Mirrors `BaseExternalToolFactory`.
#[async_trait]
pub trait ToolFactory: Send + Sync {
    fn name(&self) -> &str;
    
    async fn register_settings(&self, _settings: &mut SettingsObject) {}
    
    async fn create_tool(&self, instance_id: String) -> Box<dyn BaseExternalToolTrait>;
    
    async fn check(&self) -> crate::Result<()> {
        Ok(())
    }
    
    async fn check_path(&self, _path: &std::path::Path) -> crate::Result<()> {
        Ok(())
    }
}

/// Tool trait. Mirrors `BaseExternalTool` virtual methods.
#[async_trait]
pub trait BaseExternalToolTrait: Send + Sync {
    async fn run(&self) -> crate::Result<()>;
}

/// Detached tool factory. Mirrors `BaseDetachedToolFactory`.
#[async_trait]
pub trait DetachedToolFactory: ToolFactory {
    async fn create_detached_tool(&self, instance_id: String) -> Box<dyn BaseDetachedToolTrait>;
}

/// Detached tool trait.
#[async_trait]
pub trait BaseDetachedToolTrait: Send + Sync {
    async fn run(&self) -> crate::Result<()>;
}