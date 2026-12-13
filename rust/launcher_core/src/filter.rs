// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `Filter` from `launcher/Filter.h/cpp`.
//! Combinator-based filtering logic.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Filter type. Mirrors `Filter::Type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum FilterType {
    Accept = 0,
    Reject = 1,
}

/// Filter combinator. Mirrors `Filter` combinators.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Filter {
    /// Accept all
    All,
    /// Reject all
    None,
    /// Match by name (glob pattern)
    Name(String),
    /// Match by regex
    Regex(String),
    /// Match by path prefix
    PathPrefix(String),
    /// Combine filters with AND
    And(Vec<Filter>),
    /// Combine filters with OR
    Or(Vec<Filter>),
    /// Negate a filter
    Not(Box<Filter>),
    /// Custom function (serialized as type name)
    Custom(String),
}

impl Filter {
    /// Check if a path matches this filter.
    pub fn matches(&self, path: &Path) -> bool {
        let path_str = path.to_string_lossy();
        match self {
            Filter::All => true,
            Filter::None => false,
            Filter::Name(pattern) => glob_match(pattern, &path_str),
            Filter::Regex(pattern) => regex_match(pattern, &path_str),
            Filter::PathPrefix(prefix) => path_str.starts_with(prefix),
            Filter::And(filters) => filters.iter().all(|f| f.matches(path)),
            Filter::Or(filters) => filters.iter().any(|f| f.matches(path)),
            Filter::Not(filter) => !filter.matches(path),
            Filter::Custom(_) => false, // Would need custom registry
        }
    }

    /// Create a filter that accepts all.
    pub fn accept_all() -> Self {
        Filter::All
    }

    /// Create a filter that rejects all.
    pub fn reject_all() -> Self {
        Filter::None
    }

    /// Create a name filter (glob pattern).
    pub fn name(pattern: impl Into<String>) -> Self {
        Filter::Name(pattern.into())
    }

    /// Create a regex filter.
    pub fn regex(pattern: impl Into<String>) -> Self {
        Filter::Regex(pattern.into())
    }

    /// Create a path prefix filter.
    pub fn path_prefix(prefix: impl Into<String>) -> Self {
        Filter::PathPrefix(prefix.into())
    }
}

/// Simple glob matching.
fn glob_match(pattern: &str, text: &str) -> bool {
    let mut p = pattern.chars().peekable();
    let mut t = text.chars().peekable();

    while let (Some(pc), Some(tc)) = (p.next(), t.next()) {
        match pc {
            '*' => {
                // Match zero or more characters
                if p.peek().is_none() {
                    return true; // * at end matches everything
                }
                let next_p = p.peek().unwrap();
                // Skip until we find next_p
                while let Some(&tc2) = t.peek() {
                    if tc2 == *next_p {
                        break;
                    }
                    t.next();
                }
            }
            '?' => {
                // Match exactly one character
                continue;
            }
            _ => {
                if pc != tc {
                    return false;
                }
            }
        }
    }

    // Check if remaining pattern is only *
    p.all(|c| c == '*')
}

/// Simple regex matching.
fn regex_match(pattern: &str, text: &str) -> bool {
    regex::Regex::new(pattern).map(|re| re.is_match(text)).unwrap_or(false)
}

impl Default for Filter {
    fn default() -> Self {
        Filter::All
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_filter_all() {
        assert!(Filter::All.matches(Path::new("any/path")));
        assert!(!Filter::None.matches(Path::new("any/path")));
    }

    #[test]
    fn test_filter_name() {
        let f = Filter::name("*.txt");
        assert!(f.matches(Path::new("file.txt")));
        assert!(f.matches(Path::new("dir/file.txt")));
        assert!(!f.matches(Path::new("file.rs")));
    }

    #[test]
    fn test_filter_and_or() {
        let f = Filter::And(vec![Filter::name("*.txt"), Filter::path_prefix("src/")]);
        assert!(f.matches(Path::new("src/file.txt")));
        assert!(!f.matches(Path::new("src/file.rs")));
        assert!(!f.matches(Path::new("lib/file.txt")));

        let f = Filter::Or(vec![Filter::name("*.txt"), Filter::name("*.rs")]);
        assert!(f.matches(Path::new("file.txt")));
        assert!(f.matches(Path::new("file.rs")));
        assert!(!f.matches(Path::new("file.py")));
    }

    #[test]
    fn test_filter_not() {
        let f = Filter::Not(Box::new(Filter::name("*.tmp")));
        assert!(f.matches(Path::new("file.txt")));
        assert!(!f.matches(Path::new("file.tmp")));
    }
}