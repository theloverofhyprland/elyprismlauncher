// SPDX-License-Identifier: GPL-3.0-only

//! Port of the ordering half of `launcher/java/JavaInstall.cpp`
//! (`operator<`, `operator==`, `operator>`).
//!
//! The C++ dynamic_cast fallbacks to `BaseVersion` ordering disappear here:
//! in Rust the type is static, so the comparison is total on `JavaInstall`.

use std::cmp::Ordering;

use ely_stringutils::natural_compare;

/// Mirrors `class JavaInstall` (only the fields that take part in ordering).
#[derive(Debug, Clone)]
pub struct JavaInstall {
    pub arch: String,
    pub id: i32,
    pub path: String,
}

impl JavaInstall {
    /// Mirrors `bool JavaInstall::operator==(const JavaInstall& rhs) const`.
    pub fn eq_install(&self, rhs: &JavaInstall) -> bool {
        self.arch.eq_ignore_ascii_case(&rhs.arch)
            && self.id == rhs.id
            && self.path.eq_ignore_ascii_case(&rhs.path)
    }

    /// Mirrors `bool JavaInstall::operator<(const JavaInstall& rhs) const`:
    /// arch by natural compare (case-insensitive), then id, then path.
    pub fn cmp_install(&self, rhs: &JavaInstall) -> Ordering {
        let arch_cmp = natural_compare(&self.arch, &rhs.arch, true);
        if arch_cmp != Ordering::Equal {
            return arch_cmp;
        }
        let id_cmp = self.id.cmp(&rhs.id);
        if id_cmp != Ordering::Equal {
            return id_cmp;
        }
        natural_compare(&self.path, &rhs.path, true)
    }

    /// Mirrors `bool JavaInstall::operator>(const JavaInstall& rhs) const`
    /// (`!(<) && !(==)`).
    pub fn gt_install(&self, rhs: &JavaInstall) -> bool {
        self.cmp_install(rhs) == Ordering::Greater
    }
}

impl PartialOrd for JavaInstall {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp_install(other))
    }
}

impl PartialEq for JavaInstall {
    fn eq(&self, other: &Self) -> bool {
        self.eq_install(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(arch: &str, id: i32, path: &str) -> JavaInstall {
        JavaInstall { arch: arch.into(), id, path: path.into() }
    }

    #[test]
    fn arch_decides_first() {
        // natural order: "x64" < "x86"
        assert!(j("x64", 100, "/a").lt(&j("x86", 1, "/b")));
    }

    #[test]
    fn id_decides_on_equal_arch() {
        assert!(j("x64", 8, "/a").lt(&j("X64", 21, "/b")));
    }

    #[test]
    fn path_natural_order_breaks_ties() {
        assert!(j("x64", 8, "/jdk-9").lt(&j("x64", 8, "/jdk-10")));
    }

    #[test]
    fn equality_ignores_case() {
        assert_eq!(j("X64", 8, "/JDK"), j("x64", 8, "/jdk"));
    }

    #[test]
    fn gt_is_strict() {
        assert!(j("x64", 21, "/a").gt_install(&j("x64", 8, "/b")));
        assert!(!j("x64", 8, "/a").gt_install(&j("x64", 8, "/a")));
    }
}
