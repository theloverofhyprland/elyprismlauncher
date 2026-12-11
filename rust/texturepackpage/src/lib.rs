// SPDX-License-Identifier: GPL-3.0-only AND Apache-2.0

//! Port of `launcher/ui/pages/instance/TexturePackPage.h`.
//!
//! This page is a thin Qt subclass (`ExternalResourcesPage`) — its own logic
//! is page identity and the `shouldDisplay` trait check. The download-dialog
//! slots drive Qt widgets, so they stay on the C++ side.

/// Mirrors the page identity methods.
pub struct TexturePackPage;

impl TexturePackPage {
    /// `displayName()` — `tr("Texture packs")`.
    pub fn display_name() -> &'static str {
        "Texture packs"
    }
    /// `id()`.
    pub fn id() -> &'static str {
        "texturepacks"
    }
    /// `helpPage()`.
    pub fn help_page() -> &'static str {
        "Texture-packs"
    }
    /// `icon()` — `QIcon::fromTheme("resourcepacks")`.
    pub fn icon_theme_name() -> &'static str {
        "resourcepacks"
    }

    /// Mirrors `shouldDisplay()`:
    /// `m_instance->traits().contains("texturepacks")`.
    pub fn should_display(instance_traits: &[String]) -> bool {
        instance_traits.iter().any(|t| t == "texturepacks")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_constants_match() {
        assert_eq!(TexturePackPage::id(), "texturepacks");
        assert_eq!(TexturePackPage::help_page(), "Texture-packs");
        assert_eq!(TexturePackPage::icon_theme_name(), "resourcepacks");
    }

    #[test]
    fn display_gated_by_trait() {
        let traits = vec!["texturepacks".to_string()];
        assert!(TexturePackPage::should_display(&traits));
        assert!(!TexturePackPage::should_display(&[]));
    }
}
