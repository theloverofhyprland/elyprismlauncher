// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/minecraft/launch/` and `launcher/tasks/`.
//! Task framework and Minecraft launch steps.

pub mod task;
pub mod auto_install_java;
pub mod claim_account;
pub mod create_game_folders;
pub mod ensure_available_memory;
pub mod ensure_offline_libraries;
pub mod extract_natives;
pub mod launcher_part_launch;
pub mod minecraft_target;
pub mod mod_minecraft_jar;
pub mod print_instance_info;
pub mod reconstruct_assets;
pub mod scan_mod_folders;
pub mod verify_java_install;

// Re-exports
pub use auto_install_java::*;
pub use claim_account::*;
pub use create_game_folders::*;
pub use ensure_available_memory::*;
pub use ensure_offline_libraries::*;
pub use extract_natives::*;
pub use launcher_part_launch::*;
pub use minecraft_target::*;
pub use mod_minecraft_jar::*;
pub use print_instance_info::*;
pub use reconstruct_assets::*;
pub use scan_mod_folders::*;
pub use verify_java_install::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_minecraft_target() {
        let target = MinecraftTarget::parse("localhost:25565", false);
        assert_eq!(target.address, "localhost");
        assert_eq!(target.port, 25565);
    }
}