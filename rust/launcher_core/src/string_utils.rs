// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `StringUtils` from `launcher/StringUtils.h/cpp`.
//! Additional utilities beyond `natural_compare` (in `ely_stringutils` crate).

use regex::Regex;
use std::cmp::Ordering;
use uuid::Uuid;

/// Truncate a URL while keeping its readability by placing `...` in the middle of the path.
/// Mirrors `StringUtils::truncateUrlHumanFriendly`.
pub fn truncate_url_human_friendly(url: &str, max_len: usize, hard_limit: bool) -> String {
    let parsed = url::Url::parse(url).ok();
    let Some(parsed) = parsed else {
        return if url.len() <= max_len {
            url.to_string()
        } else if hard_limit {
            let mut s = url.to_string();
            let to_remove = s.len() - max_len + 3;
            if to_remove < s.len() {
                s.truncate(s.len() - to_remove);
                s.push_str("...");
            }
            s
        } else {
            url.to_string()
        };
    };

    let scheme = parsed.scheme();
    let host = parsed.host_str().unwrap_or("");
    let path = parsed.path();
    let query = parsed.query().map(|q| format!("?{}", q)).unwrap_or_default();

    let display_str = format!("{}://{}{}{}", scheme, host, path, query);
    if display_str.len() <= max_len {
        return display_str;
    }

    let path_parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let last_segment = path_parts.last().copied().unwrap_or("");

    let mut url_parts = path_parts.clone();
    if url_parts.len() >= 1 {
        url_parts.pop(); // drop the next to last path segment
    }

    let template = |parts: &[&str], last: &str| -> String {
        if parts.is_empty() {
            format!("{}://{}/.../{}{}", scheme, host, last, query)
        } else {
            format!("{}://{}/{}/.../{}{}", scheme, host, parts.join("/"), last, query)
        }
    };

    let mut url_compact = template(&url_parts, last_segment);

    while url_compact.len() > max_len && !url_parts.is_empty() {
        url_parts.pop();
        url_compact = template(&url_parts, last_segment);
    }

    if url_compact.len() > max_len && hard_limit {
        let mut s = display_str;
        let to_remove = s.len() - max_len + 3;
        if to_remove < s.len() {
            s.truncate(s.len() - to_remove);
            s.push_str("...");
        }
        s
    } else {
        url_compact
    }
}

/// Human-readable file size. Mirrors `StringUtils::humanReadableFileSize`.
pub fn human_readable_file_size(bytes: f64, use_si: bool, decimal_points: usize) -> String {
    let units = if use_si {
        ["KB", "MB", "GB", "TB"]
    } else {
        ["KiB", "MiB", "GiB", "TiB"]
    };
    let scale = if use_si { 1000.0 } else { 1024.0 };

    let mut u = 0;
    let mut val = bytes;
    let r = 10.0_f64.powi(decimal_points as i32);

    while (val.abs() * r).round() / r >= scale && u < units.len() - 1 {
        val /= scale;
        u += 1;
    }

    format!("{:.2} {}", val, units[u])
}

/// Generate a random alphanumeric string. Mirrors `StringUtils::getRandomAlphaNumeric`.
pub fn get_random_alphanumeric() -> String {
    Uuid::new_v4().simple().to_string()
}

/// Split a string at the first occurrence of a separator.
/// Returns (left, right). Mirrors `StringUtils::splitFirst`.
pub fn split_first(s: &str, sep: &str, case_sensitive: bool) -> (String, String) {
    let index = if case_sensitive {
        s.find(sep)
    } else {
        s.to_lowercase().find(&sep.to_lowercase())
    };

    match index {
        Some(idx) => {
            let left = s[..idx].to_string();
            let right = s[idx + sep.len()..].to_string();
            (left, right)
        }
        None => (s.to_string(), String::new()),
    }
}

/// Split a string at the first occurrence of a character.
pub fn split_first_char(s: &str, sep: char, case_sensitive: bool) -> (String, String) {
    let index = if case_sensitive {
        s.find(sep)
    } else {
        s.to_lowercase().find(sep.to_ascii_lowercase())
    };

    match index {
        Some(idx) => {
            let left = s[..idx].to_string();
            let right = s[idx + sep.len_utf8()..].to_string();
            (left, right)
        }
        None => (s.to_string(), String::new()),
    }
}

/// Split a string at the first match of a regex.
pub fn split_first_regex(s: &str, re: &Regex) -> (String, String) {
    match re.find(s) {
        Some(m) => {
            let left = s[..m.start()].to_string();
            let right = s[m.end()..].to_string();
            (left, right)
        }
        None => (s.to_string(), String::new()),
    }
}

/// Patch HTML list to add <br> before images after </ul>. Mirrors `StringUtils::htmlListPatch`.
pub fn html_list_patch(html: &str) -> String {
    let ul_re = Regex::new(r"</\s*ul\s*>").unwrap();
    let mut result = html.to_string();

    let mut pos = 0;
    while let Some(m) = ul_re.find_at(&result, pos) {
        let after_ul = m.end();
        if let Some(img_pos) = result[after_ul..].find("<img ") {
            let absolute_img_pos = after_ul + img_pos;
            let between = &result[after_ul..absolute_img_pos].trim();
            if between.is_empty() {
                result.insert_str(after_ul, "<br>");
                pos = after_ul + 4; // skip past inserted <br>
            } else {
                pos = absolute_img_pos;
            }
        } else {
            break;
        }
    }
    result
}

/// Natural compare (re-export from ely_stringutils if available, fallback here).
pub fn natural_compare(s1: &str, s2: &str, case_insensitive: bool) -> Ordering {
    // Delegate to the existing crate implementation if available
    // For now, inline simplified version
    let c1v: Vec<char> = s1.chars().collect();
    let c2v: Vec<char> = s2.chars().collect();

    let mut l1 = 0usize;
    let mut l2 = 0usize;
    let n1 = c1v.len();
    let n2 = c2v.len();

    while l1 <= n1 && l2 <= n2 {
        let mut c1 = c1v.get(l1).copied();
        while c1.map(|c| c.is_whitespace()).unwrap_or(false) {
            l1 += 1;
            c1 = c1v.get(l1).copied();
        }
        let mut c2 = c2v.get(l2).copied();
        while c2.map(|c| c.is_whitespace()).unwrap_or(false) {
            l2 += 1;
            c2 = c2v.get(l2).copied();
        }

        if c1.map(|c| c.is_ascii_digit()).unwrap_or(false)
            && c2.map(|c| c.is_ascii_digit()).unwrap_or(false)
        {
            while c1 == Some('0') {
                l1 += 1;
                c1 = c1v.get(l1).copied();
            }
            while c2 == Some('0') {
                l2 += 1;
                c2 = c2v.get(l2).copied();
            }

            let mut look_ahead1 = l1;
            let mut look_ahead2 = l2;
            let mut current_return = Ordering::Equal;
            loop {
                if look_ahead1 >= n1 || look_ahead2 >= n2 {
                    break;
                }
                let la1 = c1v.get(look_ahead1).copied();
                let la2 = c1v.get(look_ahead2).copied();
                let is1_digit = la1.map(|c| c.is_ascii_digit()).unwrap_or(false);
                let is2_digit = la2.map(|c| c.is_ascii_digit()).unwrap_or(false);
                if !is1_digit && !is2_digit {
                    break;
                }
                if !is1_digit {
                    return Ordering::Less;
                }
                if !is2_digit {
                    return Ordering::Greater;
                }
                if current_return == Ordering::Equal {
                    current_return = la1.unwrap().cmp(&la2.unwrap());
                }
                look_ahead1 += 1;
                look_ahead2 += 1;
            }
            if current_return != Ordering::Equal {
                return current_return;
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

    if case_insensitive {
        s1.to_lowercase().cmp(&s2.to_lowercase())
    } else {
        s1.cmp(s2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_truncate_url() {
        let url = "https://example.com/very/long/path/segments/here/file.txt?query=1";
        let truncated = truncate_url_human_friendly(url, 50, true);
        assert!(truncated.len() <= 53); // max_len + "..."
        assert!(truncated.contains("..."));
    }

    #[test]
    fn test_human_readable_size() {
        assert_eq!(human_readable_file_size(1024.0, false, 1), "1.00 KiB");
        assert_eq!(human_readable_file_size(1000.0, true, 1), "1.00 KB");
        assert_eq!(human_readable_file_size(1536.0, false, 1), "1.50 KiB");
    }

    #[test]
    fn test_split_first() {
        assert_eq!(split_first("a:b:c", ":", true), ("a".to_string(), "b:c".to_string()));
        assert_eq!(split_first("a:b:c", ":", false), ("a".to_string(), "b:c".to_string()));
        assert_eq!(split_first("no_sep", ":", true), ("no_sep".to_string(), "".to_string()));
    }

    #[test]
    fn test_get_random_alphanumeric() {
        let s1 = get_random_alphanumeric();
        let s2 = get_random_alphanumeric();
        assert_ne!(s1, s2);
        assert_eq!(s1.len(), 32); // UUID without hyphens
    }

    #[test]
    fn test_natural_compare() {
        assert_eq!(natural_compare("a2", "a10", true), Ordering::Less);
        assert_eq!(natural_compare("File 9", "File 10", true), Ordering::Less);
        assert_eq!(natural_compare("02", "2", true), Ordering::Less);
    }
}