// SPDX-License-Identifier: GPL-3.0-only
/*
 * Port of `launcher/icons/MMCIcon.cpp` / `MMCIcon.h`.
 * Original C++: Copyright (C) 2022 Sefa Eyeoglu, 2023 Trial97,
 * and work covered by the MultiMC Contributors Apache notice.
 */

//! Rust port of the `MMCIcon` instance-icon bookkeeping.
//!
//! The C++ class stores raster `QIcon` handles. This port keeps the exact
//! *decision logic* of the original but models a `QIcon` as [`Icon`]: it
//! tracks null-ness and the theme key it would lazily resolve to
//! (`QIcon::fromTheme`), without holding pixel data. Rendering stays in C++.

/// Mirrors `enum IconType : unsigned { Builtin, Transient, FileBased, ICONS_TOTAL, ToBeDeleted }`.
///
/// Declaration order matches the C++ ordinal order (except the `ICONS_TOTAL`
/// marker, which is not a variant — see [`ICONS_TOTAL`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IconType {
    Builtin = 0,
    Transient = 1,
    FileBased = 2,
    ToBeDeleted = 4,
}

/// Number of real image slots (`ICONS_TOTAL` in C++).
pub const ICONS_TOTAL: usize = 3;

impl IconType {
    /// Mirrors the postfix `operator--` on `IconType`:
    /// `FileBased -> Transient -> Builtin -> ToBeDeleted` (ToBeDeleted stays).
    pub fn decrement(&mut self) {
        *self = match *self {
            IconType::Builtin => IconType::ToBeDeleted,
            IconType::Transient => IconType::Builtin,
            IconType::FileBased => IconType::Transient,
            IconType::ToBeDeleted => IconType::ToBeDeleted,
        };
    }

    /// Array index into the `m_images[ICONS_TOTAL]` slots.
    /// `ToBeDeleted` has no slot (the C++ code would be UB in that case).
    fn index(self) -> usize {
        match self {
            IconType::Builtin => 0,
            IconType::Transient => 1,
            IconType::FileBased => 2,
            IconType::ToBeDeleted => panic!("ToBeDeleted has no image slot"),
        }
    }
}

/// Stand-in for `QIcon` (see module docs).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Icon {
    /// `QIcon()` — a null icon.
    #[default]
    Null,
    /// A concrete icon handle (the pixel data itself stays on the C++ side).
    Loaded,
    /// Mirrors what `QIcon::fromTheme(key)` would resolve to.
    FromTheme(String),
}

impl Icon {
    /// Mirrors `QIcon::isNull()`.
    pub fn is_null(&self) -> bool {
        matches!(self, Icon::Null)
    }
}

/// Mirrors `struct MMCImage { QIcon icon; QString key; QString filename; }`.
#[derive(Debug, Clone, Default)]
pub struct MMCImage {
    pub icon: Icon,
    pub key: String,
    pub filename: String,
}

impl MMCImage {
    /// Mirrors `bool present() const { return !icon.isNull() || !key.isEmpty(); }`.
    pub fn present(&self) -> bool {
        !self.icon.is_null() || !self.key.is_empty()
    }
}

/// Mirrors `struct MMCIcon`.
#[derive(Debug, Clone, Default)]
pub struct MMCIcon {
    m_key: String,
    m_name: String,
    m_images: [MMCImage; ICONS_TOTAL],
    m_current_type: IconType,
}

impl Default for IconType {
    fn default() -> Self {
        IconType::ToBeDeleted
    }
}

impl MMCIcon {
    /// Mirrors `IconType MMCIcon::type() const`.
    pub fn icon_type(&self) -> IconType {
        self.m_current_type
    }

    /// Mirrors `QString MMCIcon::name() const`.
    pub fn name(&self) -> &str {
        if !self.m_name.is_empty() {
            &self.m_name
        } else {
            &self.m_key
        }
    }

    /// Mirrors `bool MMCIcon::has(IconType _type) const`.
    pub fn has(&self, ty: IconType) -> bool {
        self.m_images[ty.index()].present()
    }

    /// Mirrors `QIcon MMCIcon::icon() const`.
    pub fn icon(&self) -> Icon {
        if self.m_current_type == IconType::ToBeDeleted {
            return Icon::Null;
        }
        let image = &self.m_images[self.m_current_type.index()];
        if !image.icon.is_null() {
            return image.icon.clone();
        }
        // FIXME (as in the C++ source): QIcon::fromTheme injection point.
        Icon::FromTheme(image.key.clone())
    }

    /// Mirrors `void MMCIcon::remove(IconType rm_type)`.
    pub fn remove(&mut self, rm_type: IconType) {
        let slot = &mut self.m_images[rm_type.index()];
        slot.filename = String::new();
        slot.icon = Icon::Null;

        let mut iter = rm_type;
        while iter != IconType::ToBeDeleted {
            if self.m_images[iter.index()].present() {
                self.m_current_type = iter;
                return;
            }
            iter.decrement();
        }
        self.m_current_type = IconType::ToBeDeleted;
    }

    /// Mirrors `void MMCIcon::replace(IconType new_type, QIcon icon, QString path)`.
    pub fn replace_icon(&mut self, new_type: IconType, icon: Icon, path: String) {
        if new_type > self.m_current_type || self.m_current_type == IconType::ToBeDeleted {
            self.m_current_type = new_type;
        }
        let slot = &mut self.m_images[new_type.index()];
        slot.icon = icon;
        slot.filename = path;
        slot.key = String::new();
    }

    /// Mirrors `void MMCIcon::replace(IconType new_type, const QString& key)`.
    pub fn replace_key(&mut self, new_type: IconType, key: String) {
        if new_type > self.m_current_type || self.m_current_type == IconType::ToBeDeleted {
            self.m_current_type = new_type;
        }
        let slot = &mut self.m_images[new_type.index()];
        slot.icon = Icon::Null;
        slot.filename = String::new();
        slot.key = key;
    }

    /// Mirrors `QString MMCIcon::getFilePath() const`.
    pub fn get_file_path(&self) -> &str {
        if self.m_current_type == IconType::ToBeDeleted {
            return "";
        }
        &self.m_images[self.m_current_type.index()].filename
    }

    /// Mirrors `bool MMCIcon::isBuiltIn() const`.
    pub fn is_built_in(&self) -> bool {
        self.m_current_type == IconType::Builtin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_icon_is_to_be_deleted() {
        let icon = MMCIcon::default();
        assert_eq!(icon.icon_type(), IconType::ToBeDeleted);
        assert_eq!(icon.get_file_path(), "");
        assert_eq!(icon.icon(), Icon::Null);
        assert!(!icon.is_built_in());
    }

    #[test]
    fn replace_promotes_current_type() {
        let mut icon = MMCIcon::default();
        icon.replace_icon(IconType::Builtin, Icon::Loaded, "/icons/builtin.png".into());
        assert_eq!(icon.icon_type(), IconType::Builtin);
        assert!(icon.is_built_in());
        assert_eq!(icon.get_file_path(), "/icons/builtin.png");

        // Transient outranks Builtin, so the current type moves up.
        icon.replace_key(IconType::Transient, "grass_block".into());
        assert_eq!(icon.icon_type(), IconType::Transient);
        assert!(!icon.is_built_in());
        assert!(icon.has(IconType::Transient));
        // Builtin slot is still present below it.
        assert!(icon.has(IconType::Builtin));
    }

    #[test]
    fn name_prefers_name_over_key() {
        let mut icon = MMCIcon::default();
        // `replace_key` writes m_images[..].key, NOT the `m_key` member that
        // `name()` reads — same as the C++ code. The cache owner sets m_key.
        icon.replace_key(IconType::FileBased, "some_key".into());
        assert_eq!(icon.name(), "");
        icon.m_key = "cache_key".into();
        assert_eq!(icon.name(), "cache_key");
        icon.m_name = "display name".into();
        assert_eq!(icon.name(), "display name");
    }

    #[test]
    fn icon_falls_back_to_theme_key() {
        let mut icon = MMCIcon::default();
        icon.replace_key(IconType::FileBased, "square_icon".into());
        assert_eq!(icon.icon(), Icon::FromTheme("square_icon".into()));

        // A lower-tier replace must NOT demote the current type
        // (`new_type > m_current_type` is false for Transient < FileBased).
        icon.replace_icon(IconType::Transient, Icon::Loaded, String::new());
        assert_eq!(icon.icon_type(), IconType::FileBased);
        assert_eq!(icon.icon(), Icon::FromTheme("square_icon".into()));

        // Replacing the current tier itself swaps the returned icon.
        icon.replace_icon(IconType::FileBased, Icon::Loaded, "/f.png".into());
        assert_eq!(icon.icon(), Icon::Loaded);
    }

    #[test]
    fn remove_falls_back_to_lower_tiers() {
        let mut icon = MMCIcon::default();
        icon.replace_icon(IconType::Builtin, Icon::Loaded, "/b.png".into());
        icon.replace_icon(IconType::FileBased, Icon::Loaded, "/f.png".into());
        assert_eq!(icon.icon_type(), IconType::FileBased);

        // Removing FileBased falls back through Transient (absent) to Builtin.
        icon.remove(IconType::FileBased);
        assert_eq!(icon.icon_type(), IconType::Builtin);
        assert_eq!(icon.get_file_path(), "/b.png");

        // Removing the last tier leaves ToBeDeleted.
        icon.remove(IconType::Builtin);
        assert_eq!(icon.icon_type(), IconType::ToBeDeleted);
    }

    #[test]
    fn remove_keeps_a_keyed_slot_present() {
        // C++ quirk: remove() clears filename and icon but not `key`, so a
        // theme-keyed slot stays `present()` and remove() does not fall back
        // past it.
        let mut icon = MMCIcon::default();
        icon.replace_key(IconType::FileBased, "theme_key".into());
        icon.remove(IconType::FileBased);
        assert_eq!(icon.icon_type(), IconType::FileBased);
        assert!(icon.has(IconType::FileBased));
        assert_eq!(icon.icon(), Icon::FromTheme("theme_key".into()));
    }

    #[test]
    fn decrement_walks_the_hierarchy() {
        let mut t = IconType::FileBased;
        t.decrement();
        assert_eq!(t, IconType::Transient);
        t.decrement();
        assert_eq!(t, IconType::Builtin);
        t.decrement();
        assert_eq!(t, IconType::ToBeDeleted);
        t.decrement(); // stays, mirroring the `default:` branch
        assert_eq!(t, IconType::ToBeDeleted);
    }
}
