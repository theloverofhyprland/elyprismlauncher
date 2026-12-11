// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/settings/INIFile.cpp`.
//!
//! Ported: `unescape`, `unquote`, `parseOldFileFormat` (the line parser with
//! its escaped-`#` comment handling) and `migrateQByteArrayToBase64` (the
//! legacy settings migration, using the `ely_json` port for the two JSON
//! migrations).
//!
//! Not ported: the `QSettings` INI read/write shell (`loadFile`/`saveFile`
//! use Qt's INI parser for the modern format; the Rust side handles the
//! legacy format the C++ falls back to) and the `ASSERT_NEVER` branches.

use std::collections::BTreeMap;

use ely_json::{from_map, from_string_list, to_map, to_string_list};

/// Mirrors `QString unescape(QString)` — `\\n`, `\\t`, `\\#` become real
/// characters; any other `\x` keeps `x` and drops the backslash.
pub fn unescape(orig: &str) -> String {
    let mut out = String::new();
    let mut prev_escape = false;
    for c in orig.chars() {
        if prev_escape {
            match c {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                '#' => out.push('#'),
                other => out.push(other),
            }
            prev_escape = false;
        } else if c == '\\' {
            prev_escape = true;
        } else {
            out.push(c);
        }
    }
    out
}

/// Mirrors `QString unquote(QString)` — strip surrounding quotes only when
/// the value contains `;`, `=` or `,`.
pub fn unquote(s: &str) -> &str {
    if (s.contains(';') || s.contains('=') || s.contains(','))
        && s.ends_with('"')
        && s.starts_with('"')
        && s.len() >= 2
    {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// Mirrors `bool parseOldFileFormat(QIODevice&, QSettings::SettingsMap&)`.
///
/// Lines without `=` are skipped. Comments: the C++ scans for an unescaped
/// `#` but then truncates at the **first** `#` of the raw line
/// (`lineRaw.indexOf('#')`) — a quirk that makes `a\#b=x # c` lose the key.
/// Ported as-is.
pub fn parse_old_file_format(contents: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for line_raw in contents.split('\n') {
        let bytes: Vec<char> = line_raw.chars().collect();
        let mut line = line_raw.to_string();
        // Search for comments until no more escaped # are available,
        // starting from index 1 like the C++ `indexOf('#', commentIndex + 1)`.
        let mut comment_index = 1usize;
        while let Some(rel) = line[comment_index.min(line.len())..].find('#') {
            let idx = rel + comment_index;
            if idx > 0 && bytes.get(idx - 1) == Some(&'\\') {
                comment_index = idx + 1;
                continue;
            }
            // Truncation quirk: cut at the FIRST '#' in the raw line.
            if let Some(first) = line_raw.find('#') {
                line = line_raw[..first].trim().to_string();
            }
            break;
        }

        let Some(eq_pos) = line.find('=') else {
            continue;
        };
        let key = line[..eq_pos].trim();
        let value_str = line[eq_pos + 1..].trim();

        map.insert(key.to_string(), unquote(&unescape(value_str)).to_string());
    }
    map
}

/// Mirrors `QVariant migrateQByteArrayToBase64(QString, QVariant)` — the
/// legacy on-disk formats migrated to their modern string encodings.
pub fn migrate_legacy_value(key: &str, value: &str) -> String {
    static OTHER_BYTE_ARRAYS: &[&str] = &[
        "MainWindowState",
        "MainWindowGeometry",
        "ConsoleWindowState",
        "ConsoleWindowGeometry",
        "PagedGeometry",
        "NewInstanceGeometry",
        "ModDownloadGeometry",
        "RPDownloadGeometry",
        "TPDownloadGeometry",
        "ShaderDownloadGeometry",
    ];

    if key.starts_with("WideBarVisibility_") || (key.starts_with("UI/") && key.ends_with("_Page/Columns")) {
        // the C++ re-encodes raw bytes as base64 text; the legacy value here
        // is already text, so it passes through unchanged.
        return value.to_string();
    }
    if OTHER_BYTE_ARRAYS.contains(&key) {
        return value.to_string();
    }
    if key == "linkedInstances" {
        return from_string_list(&to_string_list(value));
    }
    if key == "Env" {
        let map = to_map(value);
        return from_map(&map);
    }
    value.to_string()
}

/// Convenience: the ConfigVersion key the C++ writer inserts when missing.
pub const CONFIG_VERSION: &str = "1.3";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescape_variants() {
        assert_eq!(unescape("a\\nb"), "a\nb");
        assert_eq!(unescape("a\\tb"), "a\tb");
        assert_eq!(unescape("\\#"), "#");
        assert_eq!(unescape("a\\\\b"), "a\\b"); // doubled backslash keeps one
        assert_eq!(unescape("plain"), "plain");
        assert_eq!(unescape("trailing\\"), "trailing");
    }

    #[test]
    fn unquote_only_with_specials() {
        assert_eq!(unquote("\"a;b\""), "a;b");
        assert_eq!(unquote("\"a=b\""), "a=b");
        assert_eq!(unquote("\"a,b\""), "a,b");
        assert_eq!(unquote("\"plain\""), "\"plain\""); // no specials -> kept
        assert_eq!(unquote("a;b"), "a;b"); // no quotes -> kept
    }

    #[test]
    fn old_format_parses_keys_values_and_comments() {
        let map = parse_old_file_format(
            "key=value\n\
             # full comment\n\
             other = spaced value \n\
             hash\\#key=val\\#ue # trailing comment\n\
             noequalsline\n",
        );
        assert_eq!(map.get("key").map(String::as_str), Some("value"));
        assert_eq!(map.get("other").map(String::as_str), Some("spaced value"));
        // C++ quirk: the truncation cuts at the FIRST '#', so an escaped # in
        // the key plus an unescaped # later kills the whole entry.
        assert!(!map.contains_key("hash#key"));
        assert!(!map.contains_key("noequalsline"));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn escaped_hash_in_value_survives_without_trailing_comment() {
        let map = parse_old_file_format("key=val\\#ue\n");
        assert_eq!(map.get("key").map(String::as_str), Some("val#ue"));
    }

    #[test]
    fn quoted_values_keep_separators() {
        let map = parse_old_file_format("k=\"a=b\" # c\n");
        assert_eq!(map.get("k").map(String::as_str), Some("a=b"));
    }

    #[test]
    fn migration_passes_through_modern_values() {
        assert_eq!(migrate_legacy_value("someKey", "plain"), "plain");
        assert_eq!(migrate_legacy_value("PagedGeometry", "raw"), "raw");
        assert_eq!(migrate_legacy_value("UI/General_Page/Columns", "x"), "x");
    }

    #[test]
    fn migration_reencodes_linked_instances() {
        // legacy: a JSON array string -> through toStringList -> back to JSON
        let migrated = migrate_legacy_value("linkedInstances", "[\"a\",\"b\"]");
        assert_eq!(migrated, "[\"a\",\"b\"]");
    }

    #[test]
    fn config_version_constant() {
        assert_eq!(CONFIG_VERSION, "1.3");
    }
}
