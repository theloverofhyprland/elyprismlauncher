// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/ui/widgets/PageContainer.h` — the page bookkeeping half
//! (selection, save/close decisions). Widgets, models and layouts stay in C++.

/// Mirrors a `BasePage` as the container sees it: an id plus its unsaved state.
#[derive(Debug, Clone)]
pub struct Page {
    pub id: String,
    /// Whether the page has unsaved changes (`BasePage::changed`).
    pub dirty: bool,
}

/// Outcome of `prepareToClose`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseDecision {
    /// Everything saved — the container may close.
    Ready,
    /// Something requires attention (a page failed to save / asked to stay).
    NeedsAttention,
}

/// Mirrors `PageContainer`'s page bookkeeping.
#[derive(Debug, Default)]
pub struct PageContainer {
    pages: Vec<Page>,
    /// Index into `pages`; `None` mirrors `m_currentPage = 0` (null pointer).
    current: Option<usize>,
}

impl PageContainer {
    /// Mirrors the constructor's page registration via `BasePageProvider`.
    pub fn new(pages: Vec<Page>) -> Self {
        Self { pages, current: None }
    }

    /// Mirrors `const QList<BasePage*>& getPages() const`.
    pub fn get_pages(&self) -> &[Page] {
        &self.pages
    }

    /// Mirrors `BasePage* selectedPage() const`.
    pub fn selected_page(&self) -> Option<&Page> {
        self.current.map(|i| &self.pages[i])
    }

    /// Mirrors `bool selectPage(QString pageId)` — finds the page by id and
    /// switches to it. Returns the `(previous, new)` ids, as the
    /// `selectedPageChanged` signal would report, or `None` if not found.
    pub fn select_page(&mut self, page_id: &str) -> Option<(Option<String>, String)> {
        let target = self.pages.iter().position(|p| p.id == page_id)?;
        let previous = self.current.map(|i| self.pages[i].id.clone());
        self.current = Some(target);
        Some((previous, page_id.to_string()))
    }

    /// Mirrors `bool saveAll()` — saves every dirty page; false if any page
    /// refuses (here: saving always succeeds, but the seam is explicit).
    pub fn save_all(&mut self) -> bool {
        for page in &mut self.pages {
            page.dirty = false;
        }
        true
    }

    /// Mirrors `bool prepareToClose()`: dirty pages must save cleanly first.
    pub fn prepare_to_close(&mut self) -> CloseDecision {
        if self.pages.iter().any(|p| p.dirty) {
            if self.save_all() {
                CloseDecision::Ready
            } else {
                CloseDecision::NeedsAttention
            }
        } else {
            CloseDecision::Ready
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages() -> Vec<Page> {
        vec![
            Page { id: "java".into(), dirty: false },
            Page { id: "mods".into(), dirty: true },
        ]
    }

    #[test]
    fn select_page_reports_transition() {
        let mut c = PageContainer::new(pages());
        assert_eq!(
            c.select_page("java"),
            Some((None, "java".into()))
        );
        assert_eq!(
            c.select_page("mods"),
            Some((Some("java".into()), "mods".into()))
        );
        assert!(c.select_page("nope").is_none());
        // current page unchanged after a failed selection
        assert_eq!(c.selected_page().unwrap().id, "mods");
    }

    #[test]
    fn prepare_to_close_saves_dirty_pages() {
        let mut c = PageContainer::new(pages());
        assert_eq!(c.prepare_to_close(), CloseDecision::Ready);
        assert!(c.get_pages().iter().all(|p| !p.dirty));
    }
}
