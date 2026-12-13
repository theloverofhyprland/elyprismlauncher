// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/java/` - Java detection and management.
//! Types: JavaVersion, JavaInstall, JavaUtils, JavaChecker, JavaMetadata, JavaPerformance.

pub mod java_install;
pub mod java_install_list;
pub mod java_checker;
pub mod java_version;
pub mod java_utils;
pub mod java_performance;
pub mod java_metadata;

// Re-exports
pub use java_install::*;
pub use java_install_list::*;
pub use java_checker::*;
pub use java_version::*;
pub use java_utils::*;
pub use java_performance::*;
pub use java_metadata::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_java_version() {
        let v = JavaVersion::new("17.0.5".to_string());
        assert_eq!(v.major(), 17);
        assert_eq!(v.minor(), 0);
        assert_eq!(v.security(), 5);
    }

    #[test]
    fn test_java_version_requires_permgen() {
        let v8 = JavaVersion::new("1.8.0_302".to_string());
        assert!(v8.requires_perm_gen());
        
        let v17 = JavaVersion::new("17.0.5".to_string());
        assert!(!v17.requires_perm_gen());
    }
}