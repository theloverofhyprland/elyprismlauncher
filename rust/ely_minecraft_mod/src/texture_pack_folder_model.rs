// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `TexturePackFolderModel` from `launcher/minecraft/mod/TexturePackFolderModel.h`.
//! Model for displaying texture packs (re-uses ResourcePackFolderModel logic).

use crate::resource_pack_folder_model::ResourcePackFolderModel;

/// Texture pack folder model. Mirrors `TexturePackFolderModel`.
// Texture packs use the same metadata format as resource packs (pack.mcmeta),
// so they share the same model implementation.
pub type TexturePackFolderModel = ResourcePackFolderModel;

impl TexturePackFolderModel {
    /// Create a new texture pack folder model.
    pub fn new(root_path: std::path::PathBuf) -> Self {
        ResourcePackFolderModel::new(root_path)
    }
}