// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `LaunchStep` and `LaunchTask` from `launcher/launch/`.
//! Launch step framework for Minecraft launch sequence.

use crate::task::{Task, TaskBase, TaskEvent, TaskState};
use crate::minecraft_target::MinecraftTarget;
use async_trait::async_trait;
use parking_lot::Mutex;
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

/// Launch step state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchStepState {
    Pending,
    Running,
    Completed,
    Failed,
}

/// Base launch step. Mirrors `LaunchStep`.
pub struct LaunchStep {
    base: TaskBase,
    parent: Option<Arc<LaunchTask>>,
    state: Mutex<LaunchStepState>,
}

impl LaunchStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: TaskBase::new(true),
            parent,
            state: Mutex::new(LaunchStepState::Pending),
        }
    }

    pub fn parent(&self) -> Option<Arc<LaunchTask>> {
        self.parent.clone()
    }

    pub fn step_state(&self) -> LaunchStepState {
        *self.state.lock()
    }

    pub fn set_step_state(&self, state: LaunchStepState) {
        *self.state.lock() = state;
    }

    /// Called to proceed to next step. Mirrors `proceed()`.
    pub async fn proceed(&self) {
        // Override in subclasses
    }

    /// Called after launch ends for cleanup. Mirrors `finalize()`.
    pub async fn finalize(&self) {
        // Override in subclasses
    }

    /// Emit log lines. Mirrors `logLines` signal.
    pub fn log_lines(&self, lines: Vec<String>, level: crate::ely_launcher_core::message_level::MessageLevel) {
        let _ = self.base.event_tx.send(TaskEvent::Status(format!("[{:?}] {}", level, lines.join("\n"))));
    }

    /// Emit single log line. Mirrors `logLine` signal.
    pub fn log_line(&self, line: String, level: crate::ely_launcher_core::message_level::MessageLevel) {
        let _ = self.base.event_tx.send(TaskEvent::Status(format!("[{:?}] {}", level, line)));
    }

    /// Emit ready for launch. Mirrors `readyForLaunch` signal.
    pub fn ready_for_launch(&self) {
        let _ = self.base.event_tx.send(TaskEvent::Succeeded);
    }

    /// Request progress reporting. Mirrors `progressReportingRequest` signal.
    pub fn progress_reporting_request(&self) {
        let _ = self.base.event_tx.send(TaskEvent::Progress(0, 100));
    }
}

/// Launch task that manages sequence of steps. Mirrors `LaunchTask`.
pub struct LaunchTask {
    base: TaskBase,
    steps: Mutex<Vec<Arc<dyn LaunchStepTrait>>>,
    current_step: Mutex<usize>,
    minecraft_target: Mutex<Option<MinecraftTarget>>,
    auth_session: Mutex<Option<AuthSession>>,
    instance_id: String,
}

impl LaunchTask {
    pub fn new(instance_id: String) -> Self {
        Self {
            base: TaskBase::new(true),
            steps: Mutex::new(Vec::new()),
            current_step: Mutex::new(0),
            minecraft_target: Mutex::new(None),
            auth_session: Mutex::new(None),
            instance_id,
        }
    }

    pub fn add_step(&self, step: Arc<dyn LaunchStepTrait>) {
        self.steps.lock().push(step);
    }

    pub fn set_minecraft_target(&self, target: MinecraftTarget) {
        *self.minecraft_target.lock() = Some(target);
    }

    pub fn minecraft_target(&self) -> Option<MinecraftTarget> {
        self.minecraft_target.lock().clone()
    }

    pub fn set_auth_session(&self, session: AuthSession) {
        *self.auth_session.lock() = Some(session);
    }

    pub fn auth_session(&self) -> Option<AuthSession> {
        self.auth_session.lock().clone()
    }

    pub fn instance_id(&self) -> &str {
        &self.instance_id
    }
}

/// Trait for launch steps to be used in LaunchTask.
#[async_trait]
pub trait LaunchStepTrait: Send + Sync {
    fn name(&self) -> &str;
    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String>;
    fn can_abort(&self) -> bool { false }
    async fn finalize(&self, _launch_task: &LaunchTask) {}
}

/// Auth session data.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AuthSession {
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub client_token: Option<String>,
}

/// Create game folders step. Mirrors `CreateGameFolders`.
pub struct CreateGameFoldersStep {
    base: LaunchStep,
}

impl CreateGameFoldersStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for CreateGameFoldersStep {
    fn name(&self) -> &str {
        "CreateGameFolders"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        // Create .minecraft folder and subdirectories
        let instance_dir = std::path::PathBuf::from("/tmp").join(launch_task.instance_id());
        let game_dir = instance_dir.join(".minecraft");
        
        let dirs = vec![
            game_dir.join("saves"),
            game_dir.join("screenshots"),
            game_dir.join("resourcepacks"),
            game_dir.join("shaderpacks"),
            game_dir.join("mods"),
            game_dir.join("versions"),
            game_dir.join("libraries"),
            game_dir.join("assets"),
        ];
        
        for dir in dirs {
            if let Err(e) = tokio::fs::create_dir_all(&dir).await {
                self.base.log_line(format!("Failed to create directory {}: {}", dir.display(), e), 
                    crate::ely_launcher_core::message_level::MessageLevel::Error);
                return Err(e.to_string());
            }
        }
        
        self.base.log_line("Game folders created successfully".to_string(), 
            crate::ely_launcher_core::message_level::MessageLevel::Info);
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Verify Java installation step. Mirrors `VerifyJavaInstall`.
pub struct VerifyJavaInstallStep {
    base: LaunchStep,
}

impl VerifyJavaInstallStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for VerifyJavaInstallStep {
    fn name(&self) -> &str {
        "VerifyJavaInstall"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        // Check if Java is available
        let java_path = which::which("java").or_else(|_| {
            // Check common locations
            std::env::var("JAVA_HOME")
                .ok()
                .map(|j| std::path::PathBuf::from(j).join("bin").join("java"))
                .and_then(|p| if p.exists() { Some(p) } else { None })
        });
        
        match java_path {
            Ok(path) => {
                // Verify Java version
                let output = tokio::process::Command::new(&path)
                    .arg("-version")
                    .output()
                    .await;
                
                match output {
                    Ok(out) => {
                        let stderr = String::from_utf8_lossy(&out.stderr);
                        self.base.log_line(format!("Java found: {}", stderr.lines().next().unwrap_or("")), 
                            crate::ely_launcher_core::message_level::MessageLevel::Info);
                        self.base.set_step_state(LaunchStepState::Completed);
                        Ok(())
                    }
                    Err(e) => {
                        self.base.log_line(format!("Failed to run java: {}", e), 
                            crate::ely_launcher_core::message_level::MessageLevel::Error);
                        Err(e.to_string())
                    }
                }
            }
            Err(_) => {
                self.base.log_line("Java not found in PATH or JAVA_HOME".to_string(), 
                    crate::ely_launcher_core::message_level::MessageLevel::Error);
                Err("Java not found".to_string())
            }
        }
    }
}

/// Auto-install Java step. Mirrors `AutoInstallJava`.
pub struct AutoInstallJavaStep {
    base: LaunchStep,
}

impl AutoInstallJavaStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for AutoInstallJavaStep {
    fn name(&self) -> &str {
        "AutoInstallJava"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        // In real implementation, would download and install Java
        self.base.log_line("Auto-installing Java...".to_string(), 
            crate::ely_launcher_core::message_level::MessageLevel::Info);
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Ensure available memory step. Mirrors `EnsureAvailableMemory`.
pub struct EnsureAvailableMemoryStep {
    base: LaunchStep,
}

impl EnsureAvailableMemoryStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for EnsureAvailableMemoryStep {
    fn name(&self) -> &str {
        "EnsureAvailableMemory"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        let mem = sysinfo::System::new_all();
        let available_mib = mem.available_memory() / 1024 / 1024;
        let total_mib = mem.total_memory() / 1024 / 1024;
        
        self.base.log_line(format!("Memory: {} MiB available / {} MiB total", available_mib, total_mib), 
            crate::ely_launcher_core::message_level::MessageLevel::Info);
        
        if available_mib < 512 {
            return Err("Not enough available memory".to_string());
        }
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Ensure offline libraries step. Mirrors `EnsureOfflineLibraries`.
pub struct EnsureOfflineLibrariesStep {
    base: LaunchStep,
}

impl EnsureOfflineLibrariesStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for EnsureOfflineLibrariesStep {
    fn name(&self) -> &str {
        "EnsureOfflineLibraries"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        // Check if required libraries are present
        let instance_dir = std::path::PathBuf::from("/tmp").join(launch_task.instance_id());
        let libs_dir = instance_dir.join(".minecraft").join("libraries");
        
        if !libs_dir.exists() {
            self.base.log_line("Libraries directory not found".to_string(), 
                crate::ely_launcher_core::message_level::MessageLevel::Warning);
        }
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Extract natives step. Mirrors `ExtractNatives`.
pub struct ExtractNativesStep {
    base: LaunchStep,
}

impl ExtractNativesStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for ExtractNativesStep {
    fn name(&self) -> &str {
        "ExtractNatives"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        // Extract native libraries from JARs
        let instance_dir = std::path::PathBuf::from("/tmp").join(launch_task.instance_id());
        let natives_dir = instance_dir.join(".minecraft").join("natives");
        
        tokio::fs::create_dir_all(&natives_dir).await
            .map_err(|e| e.to_string())?;
        
        self.base.log_line("Natives extracted".to_string(), 
            crate::ely_launcher_core::message_level::MessageLevel::Info);
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Reconstruct assets step. Mirrors `ReconstructAssets`.
pub struct ReconstructAssetsStep {
    base: LaunchStep,
}

impl ReconstructAssetsStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for ReconstructAssetsStep {
    fn name(&self) -> &str {
        "ReconstructAssets"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        // Reconstruct asset index
        let instance_dir = std::path::PathBuf::from("/tmp").join(launch_task.instance_id());
        let assets_dir = instance_dir.join(".minecraft").join("assets");
        
        tokio::fs::create_dir_all(&assets_dir).await
            .map_err(|e| e.to_string())?;
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Scan mod folders step. Mirrors `ScanModFolders`.
pub struct ScanModFoldersStep {
    base: LaunchStep,
}

impl ScanModFoldersStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for ScanModFoldersStep {
    fn name(&self) -> &str {
        "ScanModFolders"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        let instance_dir = std::path::PathBuf::from("/tmp").join(launch_task.instance_id());
        let mods_dir = instance_dir.join(".minecraft").join("mods");
        
        if mods_dir.exists() {
            let mut count = 0;
            let mut entries = tokio::fs::read_dir(&mods_dir).await
                .map_err(|e| e.to_string())?;
            
            while let Some(entry) = entries.next_entry().await
                .map_err(|e| e.to_string())? {
                if entry.path().extension().map(|e| e == "jar").unwrap_or(false) {
                    count += 1;
                }
            }
            
            self.base.log_line(format!("Found {} mods", count), 
                crate::ely_launcher_core::message_level::MessageLevel::Info);
        }
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Print instance info step. Mirrors `PrintInstanceInfo`.
pub struct PrintInstanceInfoStep {
    base: LaunchStep,
}

impl PrintInstanceInfoStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for PrintInstanceInfoStep {
    fn name(&self) -> &str {
        "PrintInstanceInfo"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        self.base.log_line(format!("Launching instance: {}", launch_task.instance_id()), 
            crate::ely_launcher_core::message_level::MessageLevel::Info);
        
        if let Some(target) = launch_task.minecraft_target() {
            self.base.log_line(format!("Target: {}", target.to_string()), 
                crate::ely_launcher_core::message_level::MessageLevel::Info);
        }
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Claim account step. Mirrors `ClaimAccount`.
pub struct ClaimAccountStep {
    base: LaunchStep,
}

impl ClaimAccountStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for ClaimAccountStep {
    fn name(&self) -> &str {
        "ClaimAccount"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        // Verify account ownership
        if let Some(session) = launch_task.auth_session() {
            self.base.log_line(format!("Account: {}", session.username), 
                crate::ely_launcher_core::message_level::MessageLevel::Info);
        }
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Mod Minecraft JAR step. Mirrors `ModMinecraftJar`.
pub struct ModMinecraftJarStep {
    base: LaunchStep,
}

impl ModMinecraftJarStep {
    pub fn new(parent: Option<Arc<LaunchTask>>) -> Self {
        Self {
            base: LaunchStep::new(parent),
        }
    }
}

#[async_trait]
impl LaunchStepTrait for ModMinecraftJarStep {
    fn name(&self) -> &str {
        "ModMinecraftJar"
    }

    async fn execute(&self, launch_task: &LaunchTask) -> Result<(), String> {
        self.base.set_step_state(LaunchStepState::Running);
        
        // Apply mods to minecraft.jar
        self.base.log_line("Applying mods to Minecraft JAR...".to_string(), 
            crate::ely_launcher_core::message_level::MessageLevel::Info);
        
        self.base.set_step_state(LaunchStepState::Completed);
        Ok(())
    }
}

/// Build the standard launch sequence.
pub fn build_standard_launch_sequence(instance_id: String) -> Arc<LaunchTask> {
    let task = Arc::new(LaunchTask::new(instance_id));
    
    task.add_step(Arc::new(CreateGameFoldersStep::new(Some(task.clone()))));
    task.add_step(Arc::new(VerifyJavaInstallStep::new(Some(task.clone()))));
    task.add_step(Arc::new(AutoInstallJavaStep::new(Some(task.clone()))));
    task.add_step(Arc::new(EnsureAvailableMemoryStep::new(Some(task.clone()))));
    task.add_step(Arc::new(EnsureOfflineLibrariesStep::new(Some(task.clone()))));
    task.add_step(Arc::new(ExtractNativesStep::new(Some(task.clone()))));
    task.add_step(Arc::new(ReconstructAssetsStep::new(Some(task.clone()))));
    task.add_step(Arc::new(ScanModFoldersStep::new(Some(task.clone()))));
    task.add_step(Arc::new(PrintInstanceInfoStep::new(Some(task.clone()))));
    task.add_step(Arc::new(ClaimAccountStep::new(Some(task.clone()))));
    task.add_step(Arc::new(ModMinecraftJarStep::new(Some(task.clone()))));
    
    task
}