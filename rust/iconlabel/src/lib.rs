// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/ui/widgets/IconLabel.h`.
//!
//! The painting itself stays in C++ (`paintEvent`); this port keeps the
//! widget's state and its only piece of logic: `sizeHint`.

/// Mirrors `class IconLabel : public QWidget` (state only).
#[derive(Debug, Clone)]
pub struct IconLabel {
    /// Mirrors `QSize m_size`.
    pub size: (i32, i32),
    /// Mirrors `QIcon m_icon` — a null/absent icon is `None`.
    pub icon: Option<()>,
}

impl IconLabel {
    /// Mirrors `explicit IconLabel(QWidget* parent, QIcon icon, QSize size)`.
    pub fn new(icon: Option<()>, size: (i32, i32)) -> Self {
        Self { size, icon }
    }

    /// Mirrors `virtual QSize sizeHint() const` — the icon size.
    pub fn size_hint(&self) -> (i32, i32) {
        self.size
    }

    /// Mirrors `void setIcon(QIcon icon)`.
    pub fn set_icon(&mut self, icon: Option<()>) {
        self.icon = icon;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_hint_follows_constructor_size() {
        let w = IconLabel::new(Some(()), (16, 16));
        assert_eq!(w.size_hint(), (16, 16));
    }

    #[test]
    fn set_icon_replaces_state() {
        let mut w = IconLabel::new(None, (32, 32));
        assert!(w.icon.is_none());
        w.set_icon(Some(()));
        assert!(w.icon.is_some());
    }
}
