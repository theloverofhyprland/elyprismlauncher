// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/helpers/ExportToModList.cpp`.
//!
//! The `Mod*` input becomes a plain [`ModInfo`] snapshot (the metadata
//! `version()` fallback folded in at call sites). Formats, the
//! OptionalData bit flags and every quirk are preserved:
//! - HTML escapes with Qt's `toHtmlEscaped` set,
//! - Markdown escaping of `` \`*_{}[]<>()#+-.!| `` (note: not `~`),
//! - CSV: a single author is unquoted, several are joined with `,` and
//!   wrapped in quotes (but not escaped),
//! - the line template is expanded by sequential `{name}`-style replaces,
//!   so a substituted value containing a later placeholder is expanded too
//!   (kept as-is, matching QString::replace chaining).

use serde_json::{Map, Value};

/// Mirrors `enum Formats`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formats {
    Html,
    Markdown,
    PlainTxt,
    Json,
    Csv,
    Custom,
}

/// Mirrors `enum OptionalDataValue` / `QFlags OptionalData`.
pub mod extra {
    pub const NONE: u32 = 0;
    pub const AUTHORS: u32 = 1 << 0;
    pub const URL: u32 = 1 << 1;
    pub const VERSION: u32 = 1 << 2;
    pub const FILE_NAME: u32 = 1 << 3;
}

/// Snapshot of the `Mod*` fields the exporters use.
#[derive(Debug, Clone, Default)]
pub struct ModInfo {
    pub name: String,
    pub mod_id: String,
    pub homepage: String,
    pub version: String,
    /// `meta->version().toString()` fallback source
    pub meta_version: Option<String>,
    pub authors: Vec<String>,
    pub file_name: String,
}

impl ModInfo {
    /// Mirrors the `ver.isEmpty() && meta != nullptr` fallback.
    fn version_or_meta(&self) -> String {
        if self.version.is_empty() {
            if let Some(mv) = &self.meta_version {
                return mv.clone();
            }
        }
        self.version.clone()
    }
}

/// Mirrors `QString::toHtmlEscaped()` (& < > " ').
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Mirrors `toMarkdownEscaped`.
pub fn to_markdown_escaped(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for ch in src.chars() {
        if "\\`*_{}[]<>()#+-.!|".contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// Mirrors `toHTML`.
pub fn to_html(mods: &[ModInfo], extra_data: u32) -> String {
    let mut lines = Vec::new();
    for m in mods {
        let mut mod_name = html_escape(&m.name);
        if extra_data & extra::URL != 0 && !m.homepage.is_empty() {
            mod_name = format!("<a href=\"{}\">{}</a>", html_escape(&m.homepage), mod_name);
        }
        let mut line = mod_name;
        if extra_data & extra::VERSION != 0 {
            let ver = m.version_or_meta();
            if !ver.is_empty() {
                line += &format!(" [{}]", html_escape(&ver));
            }
        }
        if extra_data & extra::AUTHORS != 0 && !m.authors.is_empty() {
            line += &format!(" by {}", html_escape(&m.authors.join(", ")));
        }
        if extra_data & extra::FILE_NAME != 0 {
            line += &format!(" ({})", html_escape(&m.file_name));
        }
        lines.push(format!("<li>{line}</li>"));
    }
    format!("<html><body><ul>\n\t{}\n</ul></body></html>", lines.join("\n\t"))
}

/// Mirrors `toMarkdown`.
pub fn to_markdown(mods: &[ModInfo], extra_data: u32) -> String {
    let mut lines = Vec::new();
    for m in mods {
        let mut mod_name = to_markdown_escaped(&m.name);
        if extra_data & extra::URL != 0 && !m.homepage.is_empty() {
            mod_name = format!("[{}]({})", mod_name, m.homepage);
        }
        let mut line = mod_name;
        if extra_data & extra::VERSION != 0 {
            let ver = to_markdown_escaped(&m.version_or_meta());
            if !ver.is_empty() {
                line += &format!(" [{ver}]");
            }
        }
        if extra_data & extra::AUTHORS != 0 && !m.authors.is_empty() {
            line += &format!(" by {}", to_markdown_escaped(&m.authors.join(", ")));
        }
        if extra_data & extra::FILE_NAME != 0 {
            line += &format!(" ({})", to_markdown_escaped(&m.file_name));
        }
        lines.push(format!("- {line}"));
    }
    lines.join("\n")
}

/// Mirrors `toPlainTXT`.
pub fn to_plain_txt(mods: &[ModInfo], extra_data: u32) -> String {
    let mut lines = Vec::new();
    for m in mods {
        let mut line = m.name.clone();
        if extra_data & extra::URL != 0 && !m.homepage.is_empty() {
            line += &format!(" ({})", m.homepage);
        }
        if extra_data & extra::VERSION != 0 {
            let ver = m.version_or_meta();
            if !ver.is_empty() {
                line += &format!(" [{ver}]");
            }
        }
        if extra_data & extra::AUTHORS != 0 && !m.authors.is_empty() {
            line += &format!(" by {}", m.authors.join(", "));
        }
        if extra_data & extra::FILE_NAME != 0 {
            line += &format!(" ({})", m.file_name);
        }
        lines.push(line);
    }
    lines.join("\n")
}

/// Mirrors `toJSON` — an array of objects (only non-empty fields set).
pub fn to_json(mods: &[ModInfo], extra_data: u32) -> String {
    let mut lines = Vec::new();
    for m in mods {
        let mut line = Map::new();
        line.insert("name".into(), Value::String(m.name.clone()));
        if extra_data & extra::URL != 0 && !m.homepage.is_empty() {
            line.insert("url".into(), Value::String(m.homepage.clone()));
        }
        if extra_data & extra::VERSION != 0 {
            let ver = m.version_or_meta();
            if !ver.is_empty() {
                line.insert("version".into(), Value::String(ver));
            }
        }
        if extra_data & extra::AUTHORS != 0 && !m.authors.is_empty() {
            line.insert(
                "authors".into(),
                Value::Array(m.authors.iter().map(|a| Value::String(a.clone())).collect()),
            );
        }
        if extra_data & extra::FILE_NAME != 0 {
            line.insert("filename".into(), Value::String(m.file_name.clone()));
        }
        lines.push(Value::Object(line));
    }
    // QJsonDocument::toJson: compact for arrays-of-objects would be
    // "[{...}]" — Qt default toJson() is QJsonDocument::Indented? No —
    // default is Compact. Match compact with no spaces.
    Value::Array(lines).to_string()
}

/// Mirrors `toCSV` — single author unquoted, many quoted with `,` join.
pub fn to_csv(mods: &[ModInfo], extra_data: u32) -> String {
    let mut lines = Vec::new();
    for m in mods {
        let mut data = vec![m.name.clone()];
        if extra_data & extra::URL != 0 {
            data.push(m.homepage.clone());
        }
        if extra_data & extra::VERSION != 0 {
            data.push(m.version_or_meta());
        }
        if extra_data & extra::AUTHORS != 0 {
            let authors = if m.authors.len() == 1 {
                m.authors[m.authors.len() - 1].clone()
            } else if m.authors.len() > 1 {
                format!("\"{}\"", m.authors.join(","))
            } else {
                String::new()
            };
            data.push(authors);
        }
        if extra_data & extra::FILE_NAME != 0 {
            data.push(m.file_name.clone());
        }
        lines.push(data.join(","));
    }
    lines.join("\n")
}

/// Mirrors `exportToModList(mods, format, extraData)`.
pub fn export_to_mod_list(mods: &[ModInfo], format: Formats, extra_data: u32) -> String {
    match format {
        Formats::Html => to_html(mods, extra_data),
        Formats::Markdown => to_markdown(mods, extra_data),
        Formats::PlainTxt => to_plain_txt(mods, extra_data),
        Formats::Json => to_json(mods, extra_data),
        Formats::Csv => to_csv(mods, extra_data),
        Formats::Custom => format!("unknown format:{}", Formats::Custom as u8),
    }
}

/// Mirrors `exportToModList(mods, lineTemplate)` — sequential replaces in
/// the order {name} {mod_id} {url} {version} {authors} {filename}.
pub fn export_to_mod_list_template(mods: &[ModInfo], line_template: &str) -> String {
    let mut lines = Vec::new();
    for m in mods {
        let ver = m.version_or_meta();
        let line = line_template
            .replace("{name}", &m.name)
            .replace("{mod_id}", &m.mod_id)
            .replace("{url}", &m.homepage)
            .replace("{version}", &ver)
            .replace("{authors}", &m.authors.join(", "))
            .replace("{filename}", &m.file_name);
        lines.push(line);
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ModInfo {
        ModInfo {
            name: "AppleSkin".into(),
            mod_id: "appleskin".into(),
            homepage: "https://modrinth.com/mod/appleskin".into(),
            version: "2.5.1".into(),
            meta_version: None,
            authors: vec!["sk1er".into()],
            file_name: "appleskin.jar".into(),
        }
    }

    #[test]
    fn html_escapes_and_links() {
        let mut m = sample();
        m.name = "a<b>&\"c\"".into();
        let out = to_html(&[m], extra::URL | extra::VERSION);
        assert!(out.contains("<a href=\"https://modrinth.com/mod/appleskin\">a&lt;b&gt;&amp;&quot;c&quot;</a> [2.5.1]</li>"));
        assert!(out.starts_with("<html><body><ul>\n\t"));
        assert!(out.ends_with("\n</ul></body></html>"));
    }

    #[test]
    fn markdown_escaping() {
        assert_eq!(to_markdown_escaped("a*b[c]"), "a\\*b\\[c\\]");
        // '.' and '-' and '!' escaped too
        assert_eq!(to_markdown_escaped("v1.2-a!"), "v1\\.2\\-a\\!");
    }

    #[test]
    fn csv_single_vs_multi_author() {
        let mut m = sample();
        let one = to_csv(&[m.clone()], extra::AUTHORS);
        assert!(one.ends_with("sk1er"));
        m.authors = vec!["a".into(), "b".into()];
        let two = to_csv(&[m], extra::AUTHORS);
        assert!(two.ends_with("\"a,b\""));
    }

    #[test]
    fn json_shape() {
        let out = to_json(&[sample()], extra::URL | extra::VERSION | extra::AUTHORS | extra::FILE_NAME);
        assert!(out.contains("\"name\":\"AppleSkin\""));
        assert!(out.contains("\"authors\":[\"sk1er\"]"));
        assert!(out.contains("\"filename\":\"appleskin.jar\""));
    }

    #[test]
    fn plain_and_empty_fields_skipped() {
        let m = ModInfo { name: "X".into(), ..Default::default() };
        let out = to_plain_txt(&[m], extra::URL | extra::VERSION | extra::AUTHORS | extra::FILE_NAME);
        // URL/Version/Authors are skipped when empty, but FileName has no
        // emptiness check in the C++ � the empty parens stay
        assert_eq!(out, "X ()");
    }

    #[test]
    fn meta_version_fallback() {
        let m = ModInfo { version: "".into(), meta_version: Some("1.0.0-meta".into()), ..Default::default() };
        let out = to_plain_txt(&[m], extra::VERSION);
        assert_eq!(out, " [1.0.0-meta]");
    }

    #[test]
    fn template_expansion_order() {
        let m = ModInfo { name: "{url}".into(), homepage: "h".into(), ..Default::default() };
        // name is replaced first; its {url} is then expanded too — C++ quirk
        let out = export_to_mod_list_template(&[m], "{name}|{url}");
        assert_eq!(out, "h|h");
    }

    #[test]
    fn unknown_format_message() {
        assert_eq!(export_to_mod_list(&[], Formats::Custom, 0), "unknown format:5");
    }
}
