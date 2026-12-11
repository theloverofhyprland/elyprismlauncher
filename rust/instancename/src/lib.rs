// SPDX-License-Identifier: GPL-3.0-only

//! Port of `struct InstanceName` from `launcher/InstanceTask.h/.cpp`.
//!
//! Tracks the original name/version of a modpack instance and an optional
//! user-modified name. The dialog helpers in the same files
//! (`askForChangingInstanceName` etc.) are Qt UI and stay in C++.

/// Mirrors `struct InstanceName`.
#[derive(Debug, Clone, Default)]
pub struct InstanceName {
    m_original_name: String,
    m_original_version: String,
    m_modified_name: String,
}

impl InstanceName {
    /// Mirrors `InstanceName(QString name, QString version)`.
    pub fn new(name: &str, version: &str) -> Self {
        Self {
            m_original_name: name.to_string(),
            m_original_version: version.to_string(),
            m_modified_name: String::new(),
        }
    }

    /// Mirrors `QString name() const`.
    pub fn name(&self) -> String {
        if !self.m_modified_name.is_empty() {
            return self.modified_name();
        }
        if !self.m_original_version.is_empty() {
            return format!("{} {}", self.m_original_name, self.m_original_version);
        }
        self.m_original_name.clone()
    }

    /// Mirrors `QString originalName() const`.
    pub fn original_name(&self) -> &str {
        &self.m_original_name
    }

    /// Mirrors `QString modifiedName() const`.
    pub fn modified_name(&self) -> String {
        if !self.m_modified_name.is_empty() {
            return self.m_modified_name.clone();
        }
        self.m_original_name.clone()
    }

    /// Mirrors `QString version() const`.
    pub fn version(&self) -> &str {
        &self.m_original_version
    }

    /// Mirrors `void setName(QString name)`.
    pub fn set_name(&mut self, name: &str) {
        self.m_modified_name = name.to_string();
    }

    /// Mirrors `void setName(InstanceName& other)`.
    pub fn set_name_from(&mut self, other: &InstanceName) {
        self.m_original_name = other.m_original_name.clone();
        self.m_original_version = other.m_original_version.clone();
        self.m_modified_name = other.m_modified_name.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_joins_original_and_version() {
        let n = InstanceName::new("Fabulous", "1.20.1");
        assert_eq!(n.name(), "Fabulous 1.20.1");
        assert_eq!(n.original_name(), "Fabulous");
        assert_eq!(n.version(), "1.20.1");
    }

    #[test]
    fn no_version_returns_plain_name() {
        let n = InstanceName::new("Vanilla", "");
        assert_eq!(n.name(), "Vanilla");
    }

    #[test]
    fn modified_name_wins() {
        let mut n = InstanceName::new("Fabulous", "1.20.1");
        n.set_name("My Instance");
        assert_eq!(n.name(), "My Instance");
        assert_eq!(n.modified_name(), "My Instance");
        // original fields are untouched
        assert_eq!(n.original_name(), "Fabulous");
    }

    #[test]
    fn copy_from_other_takes_all_fields() {
        let mut a = InstanceName::new("A", "1.0");
        let mut b = InstanceName::new("B", "2.0");
        b.set_name("Renamed");
        a.set_name_from(&b);
        assert_eq!(a.name(), "Renamed");
        assert_eq!(a.version(), "2.0");
    }
}
