// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `PageContainer` — mirrors `launcher/ui/widgets/PageContainer.h`.
//! Container for settings pages with sidebar.

use cxx_qt_lib::{QString, QList};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QLayout>);
        type QLayout;

        include!(<QSortFilterProxyModel>);
        type QSortFilterProxyModel;

        include!(<QModelIndex>);
        type QModelIndex;

        include!(<BasePage>);
        type BasePage;

        include!(<BasePageContainer>);
        type BasePageContainer;

        include!(<BasePageProvider>);
        type BasePageProvider;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/PageContainer.h");
        type PageContainer;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type PageContainerRust = super::PageContainerRust;

        #[qinvokable]
        #[cxx_name = "addButtons"]
        fn add_buttons_widget(self: Pin<&mut Self>, buttons: &QWidget);

        #[qinvokable]
        #[cxx_name = "addButtons"]
        fn add_buttons_layout(self: Pin<&mut Self>, buttons: &QLayout);

        #[qinvokable]
        #[cxx_name = "useSidebarStyle"]
        fn use_sidebar_style(self: Pin<&mut Self>, sidebar: bool);

        #[qinvokable]
        #[cxx_name = "prepareToClose"]
        fn prepare_to_close(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "saveAll"]
        fn save_all(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "requestClose"]
        fn request_close(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "selectPage"]
        fn select_page(self: Pin<&mut Self>, page_id: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "selectedPage"]
        fn selected_page(&self) -> Box<BasePage>;

        #[qinvokable]
        #[cxx_name = "getPage"]
        fn get_page(self: Pin<&mut Self>, page_id: &QString) -> Box<BasePage>;

        #[qinvokable]
        #[cxx_name = "getPages"]
        fn get_pages(&self) -> QList<BasePage>;

        #[qinvokable]
        #[cxx_name = "refreshContainer"]
        fn refresh_container(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "setParentContainer"]
        fn set_parent_container(self: Pin<&mut Self>, container: &BasePageContainer);

        #[qinvokable]
        #[cxx_name = "changeEvent"]
        fn change_event(self: Pin<&mut Self>, event: &QEvent);

        #[qinvokable]
        #[cxx_name = "hidePageList"]
        fn hide_page_list(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "help"]
        fn help(self: Pin<&mut Self>);

        #[qsignal]
        fn selectedPageChanged(self: Pin<&mut Self>, previous: &BasePage, selected: &BasePage);
    }
}

#[derive(Default)]
pub struct PageContainerRust {}

impl ffi::PageContainerRust {
    pub fn new(_provider: *mut ffi::BasePageProvider, _default_id: &QString) -> Self {
        Self {}
    }

    pub fn add_buttons_widget(mut self: Pin<&mut Self>, _buttons: &ffi::QWidget) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn add_buttons_layout(mut self: Pin<&mut Self>, _buttons: &ffi::QLayout) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn use_sidebar_style(mut self: Pin<&mut Self>, _sidebar: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn prepare_to_close(&self) -> bool {
        true
    }

    pub fn save_all(&self) -> bool {
        true
    }

    pub fn request_close(&self) -> bool {
        false
    }

    pub fn select_page(mut self: Pin<&mut Self>, _page_id: &QString) -> bool {
        true
    }

    pub fn selected_page(&self) -> Box<ffi::BasePage> {
        Box::new(ffi::BasePage::default())
    }

    pub fn get_page(mut self: Pin<&mut Self>, _page_id: &QString) -> Box<ffi::BasePage> {
        Box::new(ffi::BasePage::default())
    }

    pub fn get_pages(&self) -> ffi::QList<ffi::BasePage> {
        ffi::QList::default()
    }

    pub fn refresh_container(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_parent_container(mut self: Pin<&mut Self>, _container: &ffi::BasePageContainer) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn change_event(mut self: Pin<&mut Self>, _event: &ffi::QEvent) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn hide_page_list(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn help(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn selected_page_changed(mut self: Pin<&mut Self>, _previous: &ffi::BasePage, _selected: &ffi::BasePage) {
        // Signal emission handled by cxx-qt
    }
}