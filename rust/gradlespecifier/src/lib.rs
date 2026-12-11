// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/minecraft/GradleSpecifier.h` — parsing Maven-style
//! coordinates `group:artifact:version[:classifier][@extension]`.
//!
//! The C++ uses an anchored regex
//! `([^:@]+):([^:@]+):([^:@]+)(?::([^:@]+))?(?:@([^:@]+))?`; the port
//! hand-parses with the same acceptance rules (no regex dependency):
//! - exactly 3 or 4 colon-separated segments, all non-empty;
//! - `@` may appear only in the final segment, splitting off the extension;
//! - an empty extension (`...@`) makes the whole specifier invalid.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GradleSpecifier {
    valid: bool,
    group_id: String,
    artifact_id: String,
    version: String,
    classifier: String,
    extension: Option<String>,
    invalid_value: String,
}

impl GradleSpecifier {
    /// Mirrors `GradleSpecifier() { m_valid = false; }`.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Mirrors `GradleSpecifier(const QString& value)`.
    pub fn parse(value: &str) -> Self {
        let mut out = Self { invalid_value: value.to_string(), ..Default::default() };

        let (body, extension) = match value.rfind('@') {
            Some(at) => {
                let ext = &value[at + 1..];
                if ext.is_empty() || ext.contains(':') {
                    return out; // invalid: empty extension or @ before the last segment
                }
                (&value[..at], Some(ext.to_string()))
            }
            None => (value, None),
        };

        let parts: Vec<&str> = body.split(':').collect();
        if parts.len() != 3 && parts.len() != 4 {
            return out; // invalid
        }
        if parts.iter().any(|p| p.is_empty() || p.contains('@')) {
            return out; // invalid
        }

        out.valid = true;
        out.group_id = parts[0].to_string();
        out.artifact_id = parts[1].to_string();
        out.version = parts[2].to_string();
        if parts.len() == 4 {
            out.classifier = parts[3].to_string();
        }
        out.extension = extension;
        out
    }

    /// Mirrors `QString serialize() const`.
    pub fn serialize(&self) -> String {
        if !self.valid {
            return self.invalid_value.clone();
        }
        let mut out = format!("{}:{}:{}", self.group_id, self.artifact_id, self.version);
        if !self.classifier.is_empty() {
            out.push(':');
            out.push_str(&self.classifier);
        }
        if let Some(ext) = &self.extension {
            out.push('@');
            out.push_str(ext);
        }
        out
    }

    /// Mirrors `QString getFileName() const`.
    pub fn get_file_name(&self) -> String {
        if !self.valid {
            return String::new();
        }
        let mut filename = format!("{}-{}", self.artifact_id, self.version);
        if !self.classifier.is_empty() {
            filename.push('-');
            filename.push_str(&self.classifier);
        }
        filename.push('.');
        filename.push_str(self.extension.as_deref().unwrap_or("jar"));
        filename
    }

    /// Mirrors `QString toPath(const QString& filenameOverride = {}) const`.
    pub fn to_path(&self, filename_override: &str) -> String {
        if !self.valid {
            return String::new();
        }
        let filename = if filename_override.is_empty() { self.get_file_name() } else { filename_override.to_string() };
        format!("{}/{}/{}/{}", self.group_id.replace('.', "/"), self.artifact_id, self.version, filename)
    }

    pub fn is_valid(&self) -> bool {
        self.valid
    }
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn group_id(&self) -> &str {
        &self.group_id
    }
    pub fn artifact_id(&self) -> &str {
        &self.artifact_id
    }
    pub fn set_classifier(&mut self, classifier: &str) {
        self.classifier = classifier.to_string();
    }
    pub fn classifier(&self) -> &str {
        &self.classifier
    }
    pub fn extension(&self) -> Option<&str> {
        self.extension.as_deref()
    }

    /// Mirrors `QString artifactPrefix() const`.
    pub fn artifact_prefix(&self) -> String {
        format!("{}:{}", self.group_id, self.artifact_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_documented_example() {
        let s = GradleSpecifier::parse("org.gradle.test.classifiers:service:1.0:jdk15@jar");
        assert!(s.is_valid());
        assert_eq!(s.group_id(), "org.gradle.test.classifiers");
        assert_eq!(s.artifact_id(), "service");
        assert_eq!(s.version(), "1.0");
        assert_eq!(s.classifier(), "jdk15");
        assert_eq!(s.extension(), Some("jar"));
        assert_eq!(s.serialize(), "org.gradle.test.classifiers:service:1.0:jdk15@jar");
    }

    #[test]
    fn plain_coordinates() {
        let s = GradleSpecifier::parse("com.mojang:minecraft:1.20.1");
        assert!(s.is_valid());
        assert_eq!(s.classifier(), "");
        assert_eq!(s.extension(), None);
        assert_eq!(s.get_file_name(), "minecraft-1.20.1.jar");
    }

    #[test]
    fn extension_without_classifier() {
        let s = GradleSpecifier::parse("a:b:1.0@zip");
        assert!(s.is_valid());
        assert_eq!(s.classifier(), "");
        assert_eq!(s.extension(), Some("zip"));
        assert_eq!(s.get_file_name(), "b-1.0.zip");
    }

    #[test]
    fn to_path_replaces_dots() {
        let s = GradleSpecifier::parse("org.gradle.test:service:1.0:jdk15");
        assert_eq!(
            s.to_path(""),
            "org/gradle/test/service/1.0/service-1.0-jdk15.jar"
        );
        assert_eq!(s.to_path("custom.bin"), "org/gradle/test/service/1.0/custom.bin");
    }

    #[test]
    fn invalid_inputs() {
        for bad in ["", "a:b", "a:b:c:d:e", "a:b:1.0@", "a@x:b:1.0", "a:b:c:d@"] {
            let s = GradleSpecifier::parse(bad);
            assert!(!s.is_valid(), "{bad} should be invalid");
            // serialize returns the raw value for invalid specifiers
            assert_eq!(s.serialize(), bad);
        }
    }

    #[test]
    fn artifact_prefix() {
        assert_eq!(
            GradleSpecifier::parse("x.y:z:1").artifact_prefix(),
            "x.y:z"
        );
    }
}
