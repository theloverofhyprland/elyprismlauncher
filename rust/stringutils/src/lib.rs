// SPDX-License-Identifier: GPL-3.0-only

//! Port of `StringUtils::naturalCompare` from `launcher/StringUtils.cpp`.
//!
//! Natural ("human") ordering: digit runs compare numerically, leading zeros
//! and spaces are skipped, ties fall back to a plain lexicographic compare.
//!
//! Divergences from the C++ (documented on purpose):
//! - `QString::localeAwareCompare` on single chars becomes a plain `char`
//!   comparison after lowercasing — locale collation tables are not used.
//! - The C++ walks UTF-16 code units; this port walks `char`s (code points).

use std::cmp::Ordering;

/// Mirrors `QChar StringUtils::getNextChar(const QString& s, int i)` —
/// NUL past the end of the string.
fn get_next_char(s: &[char], i: usize) -> Option<char> {
    s.get(i).copied()
}

/// Mirrors `int StringUtils::naturalCompare(const QString&, const QString&, Qt::CaseSensitivity)`.
///
/// `case_insensitive` corresponds to `Qt::CaseInsensitive`.
pub fn natural_compare(s1: &str, s2: &str, case_insensitive: bool) -> Ordering {
    let c1v: Vec<char> = s1.chars().collect();
    let c2v: Vec<char> = s2.chars().collect();

    let mut l1 = 0usize;
    let mut l2 = 0usize;
    let n1 = c1v.len();
    let n2 = c2v.len();

    while l1 <= n1 && l2 <= n2 {
        // skip spaces, tabs and 0's
        let mut c1 = get_next_char(&c1v, l1);
        while c1.map(|c| c.is_whitespace()).unwrap_or(false) {
            l1 += 1;
            c1 = get_next_char(&c1v, l1);
        }
        let mut c2 = get_next_char(&c2v, l2);
        while c2.map(|c| c.is_whitespace()).unwrap_or(false) {
            l2 += 1;
            c2 = get_next_char(&c2v, l2);
        }

        if c1.map(|c| c.is_ascii_digit()).unwrap_or(false)
            && c2.map(|c| c.is_ascii_digit()).unwrap_or(false)
        {
            while c1 == Some('0') {
                l1 += 1;
                c1 = get_next_char(&c1v, l1);
            }
            while c2 == Some('0') {
                l2 += 1;
                c2 = get_next_char(&c2v, l2);
            }

            let mut look_ahead_location1 = l1;
            let mut look_ahead_location2 = l2;
            let mut current_return_value = Ordering::Equal;
            // find the last digit, setting currentReturnValue as we go if it isn't equal
            loop {
                if look_ahead_location1 > n1 || look_ahead_location2 > n2 {
                    break;
                }
                let look_ahead1 = get_next_char(&c1v, look_ahead_location1);
                let look_ahead2 = get_next_char(&c2v, look_ahead_location2);
                let is1_a_digit = look_ahead1.map(|c| c.is_ascii_digit()).unwrap_or(false);
                let is2_a_digit = look_ahead2.map(|c| c.is_ascii_digit()).unwrap_or(false);
                if !is1_a_digit && !is2_a_digit {
                    break;
                }
                if !is1_a_digit {
                    return Ordering::Less;
                }
                if !is2_a_digit {
                    return Ordering::Greater;
                }
                if current_return_value == Ordering::Equal {
                    current_return_value = look_ahead1.unwrap().cmp(&look_ahead2.unwrap());
                }
                look_ahead_location1 += 1;
                look_ahead_location2 += 1;
            }
            if current_return_value != Ordering::Equal {
                return current_return_value;
            }
        }

        let mut c1 = c1.unwrap_or('\0');
        let mut c2 = c2.unwrap_or('\0');
        if case_insensitive {
            c1 = c1.to_ascii_lowercase();
            c2 = c2.to_ascii_lowercase();
        }

        if c1 != c2 {
            return c1.cmp(&c2);
        }

        l1 += 1;
        l2 += 1;
    }

    // The two strings are the same (02 == 2) so fall back to the normal sort
    if case_insensitive {
        s1.to_lowercase().cmp(&s2.to_lowercase())
    } else {
        s1.cmp(s2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lt(a: &str, b: &str) -> bool {
        natural_compare(a, b, true) == Ordering::Less
    }

    #[test]
    fn numbers_compare_numerically() {
        assert!(lt("a2", "a10"));
        assert!(lt("File 9", "File 10"));
        assert!(natural_compare("File 10", "File 9", true) == Ordering::Greater);
    }

    #[test]
    fn leading_zeros_and_spaces_are_skipped() {
        // 02 == 2 in the digit pass; the tie falls back to a plain compare.
        assert!(natural_compare("02", "2", true) == Ordering::Less); // "02" < "2" lexicographically
        assert!(lt("File  1", "File 1")); // extra space skipped, "File 1" vs "File 1" -> fallback: shorter wins
    }

    #[test]
    fn case_insensitive() {
        assert_eq!(natural_compare("A1", "a1", true), Ordering::Equal);
        assert!(natural_compare("A1", "a1", false) != Ordering::Equal);
    }
}
