// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/Filter.h`.
//!
//! `Filter` becomes a boxed closure; the combinator constructors keep their
//! C++ names in snake_case. The `regexp` combinator is omitted — it needs a
//! regex engine; add it back with the `regex` crate if required.

pub type Filter = Box<dyn Fn(&str) -> bool>;

/// Mirrors `Filters::inverse`.
pub fn inverse(filter: Filter) -> Filter {
    Box::new(move |src| !filter(src))
}

/// Mirrors `Filters::any`.
pub fn any(filters: Vec<Filter>) -> Filter {
    Box::new(move |src| filters.iter().any(|f| f(src)))
}

/// Mirrors `Filters::equals`.
pub fn equals(pattern: &str) -> Filter {
    let pattern = pattern.to_string();
    Box::new(move |src| src == pattern)
}

/// Mirrors `Filters::equalsAny` — empty pattern list matches everything.
pub fn equals_any(patterns: Vec<String>) -> Filter {
    Box::new(move |src| patterns.is_empty() || patterns.iter().any(|p| p == src))
}

/// Mirrors `Filters::equalsOrEmpty`.
pub fn equals_or_empty(pattern: &str) -> Filter {
    let pattern = pattern.to_string();
    Box::new(move |src| src.is_empty() || src == pattern)
}

/// Mirrors `Filters::contains`.
pub fn contains(pattern: &str) -> Filter {
    let pattern = pattern.to_string();
    Box::new(move |src| src.contains(&pattern))
}

/// Mirrors `Filters::startsWith`.
pub fn starts_with(pattern: &str) -> Filter {
    let pattern = pattern.to_string();
    Box::new(move |src| src.starts_with(&pattern))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_negates() {
        let f = inverse(equals("a"));
        assert!(!f("a"));
        assert!(f("b"));
    }

    #[test]
    fn any_short_circuits() {
        let f = any(vec![equals("a"), starts_with("b")]);
        assert!(f("a"));
        assert!(f("bc"));
        assert!(!f("c"));
    }

    #[test]
    fn empty_equals_any_matches_all() {
        let f = equals_any(vec![]);
        assert!(f("anything"));
        let g = equals_any(vec!["a".into()]);
        assert!(g("a"));
        assert!(!g("b"));
    }

    #[test]
    fn equals_or_empty_matches() {
        let f = equals_or_empty("x");
        assert!(f(""));
        assert!(f("x"));
        assert!(!f("y"));
    }

    #[test]
    fn contains_and_starts_with_match() {
        assert!(contains("oo")("foo"));
        assert!(starts_with("fo")("foo"));
        assert!(!starts_with("o")("foo"));
    }
}
