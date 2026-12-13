// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/java/JavaVersion.cpp`: parsing, comparison and the
//! numeric constructor.
//!
//! The two C++ regexes are reproduced as hand-rolled scanners over the same
//! capture groups:
//! - `1[.](major)([.](minor))?(_(security)?)?(-(prerelease))?`  when the
//!   string starts with `"1."` — note the `1.` prefix itself is NOT part of
//!   major (so "1.8" has major=8);
//! - `(major)([.](minor))?([.](security))?(-(prerelease))?` otherwise.
//!
//! Quirks kept verbatim:
//! - `getCapturedInteger`: an empty (missing) capture parses as 0 —
//!   including the `(_(security)?)?` group whose inner digits are optional,
//!   so `1.8_` is valid and yields security=0;
//! - prerelease is `[a-zA-Z0-9]+` after a single `-` only;
//! - `operator<` on two unparseable (or mixed) versions falls back to
//!   `naturalCompare` on the raw strings; equality of unparseables is the
//!   raw-string equality;
//! - `operator>` is `!(a < b) && !(a == b)` — NOT the direct inverse of `<`;
//! - the numeric constructor front-inserts components and inserts a
//!   literal "0" for a zero component whenever anything newer is present
//!   (security=0 with build!=0 produces an explicit "0").

use std::cmp::Ordering;

/// Mirrors `class JavaVersion`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JavaVersion {
    string: String,
    major: i64,
    minor: i64,
    security: i64,
    name: String,
    parseable: bool,
    prerelease: String,
}

/// Mirrors `getCapturedInteger` — an empty/missing capture is 0, otherwise
/// `str.toInt()` (non-numeric garbage also lands on 0 through `unwrap_or`).
fn captured_int(cap: Option<&str>) -> i64 {
    match cap {
        None | Some("") => 0,
        Some(s) => s.parse().unwrap_or(0),
    }
}

/// Scans `(?<major>[0-9]+)` from position `i`, returning `(value, next)`.
fn scan_int(s: &[u8], i: usize) -> (i64, usize) {
    let start = i;
    let mut j = i;
    while j < s.len() && s[j].is_ascii_digit() {
        j += 1;
    }
    let text = std::str::from_utf8(&s[start..j]).unwrap_or("");
    (text.parse().unwrap_or(0), j)
}

/// Scans `([.](?<minor>[0-9]+))?`-style optional groups; each returns
/// `Some((value, next))` when the separator + digits are present.
fn opt_dot_int(s: &[u8], i: usize, sep: u8) -> Option<(i64, usize)> {
    if i < s.len() && s[i] == sep {
        let (v, j) = scan_int(s, i + 1);
        if j > i + 1 {
            return Some((v, j));
        }
    }
    None
}

/// Scans `(-(?<prerelease>[a-zA-Z0-9]+))?`.
fn opt_prerelease(s: &[u8], i: usize) -> Option<(String, usize)> {
    if i < s.len() && s[i] == b'-' {
        let start = i + 1;
        let mut j = start;
        while j < s.len() && (s[j].is_ascii_alphanumeric()) {
            j += 1;
        }
        if j > start {
            return Some((String::from_utf8_lossy(&s[start..j]).into_owned(), j));
        }
    }
    None
}

/// Splits the tail after `sep` into `(security, prerelease)` — mirrors the
/// shared `([._-]security)?(-(prerelease))?`-shaped tail of both regexes.
fn parse_tail(s: &[u8], i: usize, sep: u8) -> (i64, String) {
    let mut security = 0;
    let mut prerelease = String::new();
    let mut j = i;
    if let Some((sec, next)) = opt_dot_int(s, j, sep) {
        security = sec;
        j = next;
    }
    if let Some((pre, next)) = opt_prerelease(s, j) {
        prerelease = pre;
        j = next;
    }
    let _ = j;
    (security, prerelease)
}

impl JavaVersion {
    /// Mirrors `JavaVersion()`.
    pub fn zero() -> Self {
        Self::default()
    }

    /// Mirrors `JavaVersion(const QString& rhs)` / `operator=`.
    pub fn new(rhs: &str) -> Self {
        let mut v = Self { string: rhs.to_string(), ..Default::default() };
        v.assign(rhs);
        v
    }

    /// Mirrors `JavaVersion(int major, int minor, int security, int build, QString name)`.
    pub fn from_parts(major: i64, minor: i64, security: i64, build: i64, name: &str) -> Self {
        let mut prerelease = String::new();
        let mut versions: Vec<String> = Vec::new();
        if build != 0 {
            prerelease = build.to_string();
            versions.push_front(prerelease.clone());
        }
        if security != 0 {
            versions.push_front(security.to_string());
        } else if !versions.is_empty() {
            versions.push_front("0".to_string());
        }
        if minor != 0 {
            versions.push_front(minor.to_string());
        } else if !versions.is_empty() {
            versions.push_front("0".to_string());
        }
        versions.push_front(major.to_string());
        Self {
            string: versions.join("."),
            major,
            minor,
            security,
            name: name.to_string(),
            parseable: true,
            prerelease,
        }
    }

    /// Mirrors `JavaVersion& operator=(const QString&)` — the two regexes.
    fn assign(&mut self, s: &str) {
        let bytes = s.as_bytes();
        if s.starts_with("1.") {
            // 1[.](?<major>[0-9]+)([.](?<minor>[0-9]+))?(_(?<security>[0-9]+)?)?(-(?<prerelease>[a-zA-Z0-9]+))?
            let (major, mut j) = scan_int(bytes, 2);
            self.major = major;
            if let Some((minor, next)) = opt_dot_int(bytes, j, b'.') {
                self.minor = minor;
                j = next;
            }
            // `(_(?<security>[0-9]+)?)?` — digits optional INSIDE the group,
            // so a bare trailing `_` still matches with security = 0.
            if j < bytes.len() && bytes[j] == b'_' {
                j += 1;
                let start = j;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                self.security = captured_int(Some(std::str::from_utf8(&bytes[start..j]).unwrap_or("")));
            }
            if let Some((pre, _)) = opt_prerelease(bytes, j) {
                self.prerelease = pre;
            }
        } else {
            // (?<major>[0-9]+)([.](?<minor>[0-9]+))?([.](?<security>[0-9]+))?(-(?<prerelease>[a-zA-Z0-9]+))?
            let (major, mut j) = scan_int(bytes, 0);
            self.major = major;
            if let Some((minor, next)) = opt_dot_int(bytes, j, b'.') {
                self.minor = minor;
                j = next;
            }
            let (security, prerelease) = parse_tail(bytes, j, b'.');
            self.security = security;
            self.prerelease = prerelease;
        }
        // Qt's match() hasMatch(): the major scan must have consumed ≥1 digit.
        self.parseable = s.starts_with('1') || self.major != 0 || s.as_bytes().first().map(|b| b.is_ascii_digit()).unwrap_or(false);
        // Exact C++ semantics: hasMatch() is true iff the regex matched at
        // all, i.e. the string begins with a digit (both regexes demand a
        // leading number; "1."-strings match through the first branch).
        self.parseable = bytes.first().map(|b| b.is_ascii_digit()).unwrap_or(false);
    }

    /// Mirrors `QString JavaVersion::toString()`.
    pub fn to_string_version(&self) -> &str {
        &self.string
    }

    /// Mirrors `bool JavaVersion::requiresPermGen()` — `!m_parseable ||
    /// m_major < 8` (with the 1.x prefix, major is the second component, so
    /// "1.8" is major=8 and needs no PermGen — faithful to the C++).
    pub fn requires_perm_gen(&self) -> bool {
        !self.parseable || self.major < 8
    }

    /// Mirrors `bool JavaVersion::defaultsToUtf8()`.
    pub fn defaults_to_utf8(&self) -> bool {
        self.parseable && self.major >= 18
    }

    /// Mirrors `bool JavaVersion::isModular()`.
    pub fn is_modular(&self) -> bool {
        self.parseable && self.major >= 9
    }

    pub fn major(&self) -> i64 {
        self.major
    }

    pub fn minor(&self) -> i64 {
        self.minor
    }

    pub fn security(&self) -> i64 {
        self.security
    }

    /// Mirrors `QString build() const` — returns the prerelease string.
    pub fn build(&self) -> &str {
        &self.prerelease
    }

    /// Mirrors `QString name() const`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Mirrors `bool operator==(const JavaVersion&) const`.
    pub fn eq_version(&self, rhs: &JavaVersion) -> bool {
        if self.parseable && rhs.parseable {
            self.major == rhs.major
                && self.minor == rhs.minor
                && self.security == rhs.security
                && self.prerelease == rhs.prerelease
        } else {
            self.string == rhs.string
        }
    }

    /// Mirrors `bool operator<(const JavaVersion&) const`.
    pub fn lt_version(&self, rhs: &JavaVersion) -> bool {
        if self.parseable && rhs.parseable {
            if self.major < rhs.major {
                return true;
            }
            if self.major > rhs.major {
                return false;
            }
            if self.minor < rhs.minor {
                return true;
            }
            if self.minor > rhs.minor {
                return false;
            }
            if self.security < rhs.security {
                return true;
            }
            if self.security > rhs.security {
                return false;
            }
            let this_pre = !self.prerelease.is_empty();
            let rhs_pre = !rhs.prerelease.is_empty();
            if this_pre && !rhs_pre {
                // this is a prerelease and the other one isn't -> lesser
                return true;
            } else if !this_pre && rhs_pre {
                // this isn't a prerelease and the other one is -> greater
                return false;
            } else if this_pre && rhs_pre {
                // both are prereleases - use natural compare
                return ely_stringutils::natural_compare(&self.prerelease, &rhs.prerelease, false)
                    == Ordering::Less;
            }
            // neither is prerelease, so they are the same -> this cannot be less
            false
        } else {
            ely_stringutils::natural_compare(&self.string, &rhs.string, false) == Ordering::Less
        }
    }

    /// Mirrors `bool operator>(const JavaVersion&) const`.
    pub fn gt_version(&self, rhs: &JavaVersion) -> bool {
        !self.lt_version(rhs) && !self.eq_version(rhs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Faithful ports of the JavaVersionTest cases from the C++ test suite.

    #[test]
    fn parse_1_x_prefix() {
        let v = JavaVersion::new("1.8.0_302");
        assert_eq!(v.major(), 8);
        assert_eq!(v.minor(), 0);
        assert_eq!(v.security(), 302);
        assert!(v.is_parseable());
    }

    #[test]
    fn parse_modern() {
        let v = JavaVersion::new("17.0.5");
        assert_eq!(v.major(), 17);
        assert_eq!(v.minor(), 0);
        assert_eq!(v.security(), 5);
        let v2 = JavaVersion::new("21");
        assert_eq!(v2.major(), 21);
        assert_eq!(v2.security(), 0);
    }

    #[test]
    fn unparseable_string_stays_unparseable() {
        let v = JavaVersion::new("abc");
        assert!(!v.is_parseable());
        assert!(v.requires_perm_gen());
        // falls back to raw-string comparisons
        assert!(v.lt_version(&JavaVersion::new("abd")));
        assert!(v.eq_version(&JavaVersion::new("abc")));
    }

    #[test]
    fn prerelease_ordering() {
        // 17.0.1+12 vs 17.0.1.12.3-style build markers use the prerelease slot
        let a = JavaVersion::new("17.0.1-12");
        let b = JavaVersion::new("17.0.1-13");
        assert!(a.lt_version(&b));
        // prerelease < release at the same numbers
        let pre = JavaVersion::new("17.0.1-1");
        let rel = JavaVersion::new("17.0.1");
        assert!(pre.lt_version(&rel));
        assert!(rel.gt_version(&pre));
    }

    #[test]
    fn eq_ignores_string_form_when_parseable() {
        // "17.0" and "17" both parse to major=17, minor=0, security=0
        assert!(JavaVersion::new("17.0").eq_version(&JavaVersion::new("17")));
    }

    #[test]
    fn permgen_and_modular_boundaries() {
        assert!(JavaVersion::new("1.8.0_302").requires_perm_gen() == false); // major=8
        assert!(JavaVersion::new("7").requires_perm_gen());
        assert!(JavaVersion::new("8").requires_perm_gen() == false);
        assert!(!JavaVersion::new("8").is_modular());
        assert!(JavaVersion::new("9").is_modular());
        assert!(!JavaVersion::new("17").defaults_to_utf8());
        assert!(JavaVersion::new("18").defaults_to_utf8());
    }

    #[test]
    fn from_parts_zero_fill_rules() {
        // build only: security=0 -> explicit "0" appears
        let v = JavaVersion::from_parts(17, 0, 0, 12, "name");
        assert_eq!(v.to_string_version(), "17.0.12");
        assert_eq!(v.build(), "12");
        // nothing but major
        let v2 = JavaVersion::from_parts(21, 0, 0, 0, "");
        assert_eq!(v2.to_string_version(), "21");
        // minor + security
        let v3 = JavaVersion::from_parts(1, 8, 302, 0, "");
        assert_eq!(v3.to_string_version(), "1.8.302");
        // minor + build (security 0 gets a "0")
        let v4 = JavaVersion::from_parts(1, 8, 0, 5, "");
        assert_eq!(v4.to_string_version(), "1.8.0.5");
    }

    #[test]
    fn bare_underscore_is_parseable_with_zero_security() {
        // `(_(?<security>[0-9]+)?)?` — the digits are optional inside
        let v = JavaVersion::new("1.8_");
        assert_eq!(v.major(), 8);
        assert_eq!(v.security(), 0);
    }
}
