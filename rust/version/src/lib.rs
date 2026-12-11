// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/Version.cpp`: version string parsing (`Version::parse`)
//! and the three-way comparison (`Version::Section::operator<=>`).
//!
//! Faithful to the C++ quirks: numeric sections compare **by length first**
//! (safe here because leading zeros are stripped while parsing), `+`-appendix
//! is ignored, and `-`/space starts a pre-release section when followed by a
//! non-digit (Modrinth's "1.20 Pre-Release 1").

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionType {
    Numeric,
    Textual,
    PreRelease,
    Null,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub section_type: SectionType,
    pub value: String,
}

impl Default for Section {
    fn default() -> Self {
        Self { section_type: SectionType::Null, value: String::new() }
    }
}

impl Section {
    /// Mirrors `Version::Section::operator<=>`.
    pub fn cmp_section(&self, other: &Section) -> Ordering {
        if self.section_type == SectionType::Numeric && other.section_type == SectionType::Numeric {
            // Lengths differ; compare by length.
            let by_len = self.value.len().cmp(&other.value.len());
            if by_len != Ordering::Equal {
                return by_len;
            }
            // Compare by digits.
            return self.value.cmp(&other.value);
        }
        // One or both are null.
        if self.section_type == SectionType::Null {
            if other.section_type == SectionType::PreRelease {
                return Ordering::Greater;
            }
            return Ordering::Less;
        }
        if other.section_type == SectionType::Null {
            if self.section_type == SectionType::PreRelease {
                return Ordering::Less;
            }
            return Ordering::Greater;
        }
        // Textual comparison (differing type, or both textual/pre-release).
        let min_len = self.value.len().min(other.value.len());
        for (a, b) in self.value.chars().zip(other.value.chars()).take(min_len) {
            if a != b {
                return a.cmp(&b); // compare by rune
            }
        }
        self.value.len().cmp(&other.value.len())
    }
}

#[derive(Debug, Clone)]
pub struct Version {
    string: String,
    sections: Vec<Section>,
}

impl Version {
    pub fn new(string: &str) -> Self {
        let mut v = Self { string: string.to_string(), sections: Vec::new() };
        v.parse();
        v
    }

    pub fn to_string_version(&self) -> &str {
        &self.string
    }

    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// Mirrors `Version::parse()`.
    fn parse(&mut self) {
        let chars: Vec<char> = self.string.chars().collect();
        let len = chars.len();
        let mut i = 0;
        while i < len {
            let mut cur = Section { section_type: SectionType::Textual, value: String::new() };
            let c = chars[i];
            if c == '+' {
                break; // Ignore appendices
            }
            // Custom: the space is special to handle strings like
            // "1.20 Pre-Release 1" (needed to support Modrinth versions).
            if c == '-' || c == ' ' {
                // Add dash to component.
                cur.value.push(c);
                i += 1;
                // If the next rune is a non-digit, mark as pre-release
                // (requires >= 1 non-digit after the dash so the component
                // has length > 1).
                if i < len && !chars[i].is_ascii_digit() {
                    cur.section_type = SectionType::PreRelease;
                }
            } else if c.is_ascii_digit() {
                cur.section_type = SectionType::Numeric;
            }
            while i < len {
                let r = chars[i];
                let starts_new_section = r.is_ascii_digit() != (cur.section_type == SectionType::Numeric);
                let numeric_then_space = r == ' ' && cur.section_type == SectionType::Numeric;
                let dash_ends_run = r == '-' && cur.section_type != SectionType::PreRelease;
                if starts_new_section || numeric_then_space || dash_ends_run || r == '+' {
                    break; // Run completed (do not consume this rune)
                }
                cur.value.push(r);
                i += 1;
            }
            if !cur.value.is_empty() {
                if cur.section_type == SectionType::Numeric {
                    cur.value = cur.value.trim_start_matches('0').to_string();
                }
                self.sections.push(cur);
            }
        }
    }
}

impl PartialEq for Version {
    /// Mirrors C++ `operator==` — sections only, raw strings may differ.
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    /// Mirrors `Version::operator<=>`.
    fn cmp(&self, other: &Self) -> Ordering {
        let size = self.sections.len().max(other.sections.len());
        for i in 0..size {
            let sec1 = self.sections.get(i).cloned().unwrap_or_default();
            let sec2 = other.sections.get(i).cloned().unwrap_or_default();
            let c = sec1.cmp_section(&sec2);
            if c != Ordering::Equal {
                return c;
            }
        }
        Ordering::Equal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_numeric_ordering() {
        assert!(Version::new("1.2.3") < Version::new("1.10.0"));
        assert!(Version::new("1.10.0") < Version::new("1.11"));
        assert_eq!(Version::new("1.2.3"), Version::new("1.2.3"));
    }

    #[test]
    fn leading_zeros_are_stripped() {
        assert_eq!(Version::new("01.02"), Version::new("1.2"));
    }

    #[test]
    fn appendix_after_plus_is_ignored() {
        assert_eq!(Version::new("1.2.3+build.5"), Version::new("1.2.3"));
    }

    #[test]
    fn prerelease_orders_below_release() {
        // C++: a Null section sorts GREATER than PreRelease, so the
        // pre-release variant is the smaller one (semver-like).
        assert!(Version::new("1.20 Pre-Release 1") < Version::new("1.20"));
    }

    #[test]
    fn pre_release_marker_sections() {
        let v = Version::new("1.20 Pre-Release 1");
        let types: Vec<_> = v.sections().iter().map(|s| s.section_type).collect();
        assert_eq!(
            types,
            vec![
                SectionType::Numeric,  // 1
                SectionType::Textual,  // .
                SectionType::Numeric,  // 20
                SectionType::PreRelease, // " Pre-Release"
                SectionType::Numeric,  // 1
            ]
        );
    }
}
