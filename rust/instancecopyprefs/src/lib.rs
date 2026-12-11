// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/InstanceCopyPrefs.cpp`.
//!
//! Carries the copy-option flags and the ignore-filter regex built from them.
//! Getter methods collapse into public fields (the C++ has a getter per
//! flag); `buildIgnoreRegex` is ported exactly, including filter order.

/// Mirrors `class InstanceCopyPrefs` (all flags default to enabled, as in C++).
#[derive(Debug, Clone)]
pub struct InstanceCopyPrefs {
    pub copy_saves: bool,
    pub keep_playtime: bool,
    pub copy_game_options: bool,
    pub copy_resource_packs: bool,
    pub copy_shader_packs: bool,
    pub copy_servers: bool,
    pub copy_mods: bool,
    pub copy_screenshots: bool,
    pub use_sym_links: bool,
    pub use_hard_links: bool,
    pub link_recursively: bool,
    pub dont_link_saves: bool,
    pub use_hard_links_only: bool,
}

impl Default for InstanceCopyPrefs {
    fn default() -> Self {
        Self {
            copy_saves: true,
            keep_playtime: true,
            copy_game_options: true,
            copy_resource_packs: true,
            copy_shader_packs: true,
            copy_servers: true,
            copy_mods: true,
            copy_screenshots: true,
            use_sym_links: false,
            use_hard_links: false,
            link_recursively: false,
            dont_link_saves: false,
            use_hard_links_only: false,
        }
    }
}

impl InstanceCopyPrefs {
    /// Mirrors `QString InstanceCopyPrefs::buildIgnoreRegex(const QStringList&)`.
    pub fn build_ignore_regex(&self, additional_filters: &[&str]) -> String {
        let mut filters: Vec<&str> = Vec::new();

        if !self.copy_saves {
            filters.push("saves");
        }
        if !self.copy_game_options {
            filters.push("options.txt");
        }
        if !self.copy_resource_packs {
            filters.push("resourcepacks");
            filters.push("texturepacks");
        }
        if !self.copy_shader_packs {
            filters.push("shaderpacks");
        }
        if !self.copy_servers {
            filters.push("servers.dat");
            filters.push("servers.dat_old");
            filters.push("server-resource-packs");
        }
        if !self.copy_mods {
            filters.push("coremods");
            filters.push("mods");
            filters.push("config");
        }
        if !self.copy_screenshots {
            filters.push("screenshots");
        }
        for filter in additional_filters {
            filters.push(filter);
        }

        if !filters.is_empty() {
            const MC_ROOT: &str = "[.]?minecraft/";
            // Ensure the first filter starts with the root, then join the
            // other filters with an OR regex before the root.
            format!("{MC_ROOT}{}", filters.join(&format!("|{MC_ROOT}")))
        } else {
            String::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_enabled_gives_empty_regex() {
        assert_eq!(InstanceCopyPrefs::default().build_ignore_regex(&[]), "");
    }

    #[test]
    fn filters_are_joined_with_root() {
        let mut p = InstanceCopyPrefs::default();
        p.copy_saves = false;
        p.copy_mods = false;
        assert_eq!(
            p.build_ignore_regex(&[]),
            "[.]?minecraft/saves|[.]?minecraft/coremods|[.]?minecraft/mods|[.]?minecraft/config"
        );
    }

    #[test]
    fn resource_packs_come_in_pairs() {
        let mut p = InstanceCopyPrefs::default();
        p.copy_resource_packs = false;
        assert_eq!(
            p.build_ignore_regex(&[]),
            "[.]?minecraft/resourcepacks|[.]?minecraft/texturepacks"
        );
    }

    #[test]
    fn additional_filters_go_last() {
        let mut p = InstanceCopyPrefs::default();
        p.copy_saves = false;
        assert_eq!(
            p.build_ignore_regex(&["custom"]),
            "[.]?minecraft/saves|[.]?minecraft/custom"
        );
    }
}
