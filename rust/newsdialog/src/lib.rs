// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/ui/dialogs/NewsDialog.{h,cpp}`.
//!
//! The QWidget/QDialog shell (`.ui` form, geometry saving) stays in C++; this
//! crate carries the dialog's *decision logic*: which article is shown for a
//! selected title, and how the article-list toggle flips.
//!
//! Faithfulness notes:
//! - C++ `m_entries.constFind(title).value()` on a missing key yields a null
//!   pointer and crashes. Here `selected_article_changed` returns `Option`
//!   instead — same happy path, no UB on the unhappy one.
//! - `tr("Show article list")` strings are mirrored verbatim; real
//!   translation happens on the Qt side.

use std::collections::HashMap;

/// Mirrors `NewsEntry` (only the fields the dialog logic touches).
#[derive(Debug, Clone, PartialEq)]
pub struct NewsEntry {
    pub title: String,
    pub link: String,
    pub content: String,
}

/// What `selectedArticleChanged` would push into the UI widgets.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectedArticle {
    /// Mirrors `QString("<a href='%1'>%2</a>").arg(link, title)` for the label.
    pub title_html: String,
    /// Mirrors the text set on `currentArticleContentBrowser`.
    pub content: String,
}

/// Mirrors `NewsDialog`'s private state.
#[derive(Debug, Default)]
pub struct NewsDialogState {
    /// Mirrors `QHash<QString, NewsEntryPtr> m_entries` (title -> entry).
    entries: HashMap<String, NewsEntry>,
    m_article_list_hidden: bool,
}

impl NewsDialogState {
    /// Mirrors `NewsDialog(QList<NewsEntryPtr> entries, ...)` — builds the
    /// title -> entry map from the incoming list.
    pub fn new(entries: Vec<NewsEntry>) -> Self {
        Self {
            entries: entries
                .into_iter()
                .map(|e| (e.title.clone(), e))
                .collect(),
            m_article_list_hidden: false,
        }
    }

    /// Mirrors `bool m_article_list_hidden`.
    pub fn article_list_hidden(&self) -> bool {
        self.m_article_list_hidden
    }

    /// Mirrors `void NewsDialog::toggleArticleList()`.
    ///
    /// Returns the new hidden state and the text `toggleListButton` should
    /// show afterwards.
    pub fn toggle_article_list(&mut self) -> (bool, &'static str) {
        self.m_article_list_hidden = !self.m_article_list_hidden;
        if self.m_article_list_hidden {
            (true, "Show article list")
        } else {
            (false, "Hide article list")
        }
    }

    /// Mirrors `void NewsDialog::selectedArticleChanged(const QString&)`.
    pub fn selected_article_changed(&self, new_title: &str) -> Option<SelectedArticle> {
        self.entries.get(new_title).map(|e| SelectedArticle {
            title_html: format!("<a href='{}'>{}</a>", e.link, new_title),
            content: e.content.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> NewsDialogState {
        NewsDialogState::new(vec![NewsEntry {
            title: "Prism Launcher 9.0".into(),
            link: "https://prismlauncher.org/9".into(),
            content: "Release notes...".into(),
        }])
    }

    #[test]
    fn toggle_flips_and_swaps_button_text() {
        let mut dlg = sample();
        assert!(!dlg.article_list_hidden());

        let (hidden, text) = dlg.toggle_article_list();
        assert!(hidden);
        assert_eq!(text, "Show article list");

        let (hidden, text) = dlg.toggle_article_list();
        assert!(!hidden);
        assert_eq!(text, "Hide article list");
    }

    #[test]
    fn selection_renders_label_and_content() {
        let dlg = sample();
        let a = dlg.selected_article_changed("Prism Launcher 9.0").unwrap();
        assert_eq!(
            a.title_html,
            "<a href='https://prismlauncher.org/9'>Prism Launcher 9.0</a>"
        );
        assert_eq!(a.content, "Release notes...");
    }

    #[test]
    fn unknown_title_is_none_not_crash() {
        let dlg = sample();
        assert!(dlg.selected_article_changed("nope").is_none());
    }
}
