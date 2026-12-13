// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/minecraft/mod/` - Mods and resource packs.
//! Core types: Resource, Mod, ResourcePack, ShaderPack, TexturePack, DataPack.

pub mod metadata_handler;
pub mod mod_details;
pub mod mod_folder_model;
pub mod mod_info;
pub mod resource;
pub mod resource_folder_model;
pub mod resource_pack;
pub mod resource_pack_folder_model;
pub mod shader_pack;
pub mod shader_pack_folder_model;
pub mod texture_pack;
pub mod texture_pack_folder_model;
pub mod data_pack;
pub mod data_pack_folder_model;
pub mod world_save;

// Re-exports
pub use data_pack::*;
pub use data_pack_folder_model::*;
pub use metadata_handler::*;
pub use mod_details::*;
pub use mod_folder_model::*;
pub use mod_info::*;
pub use resource::*;
pub use resource_folder_model::*;
pub use resource_pack::*;
pub use resource_pack_folder_model::*;
pub use shader_pack::*;
pub use shader_pack_folder_model::*;
pub use texture_pack::*;
pub use texture_pack_folder_model::*;
pub use world_save::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_type() {
        assert_eq!(ResourceType::default(), ResourceType::Unknown);
    }

    #[test]
    fn test_resource_status() {
        assert_eq!(ResourceStatus::default(), ResourceStatus::Unknown);
    }
}