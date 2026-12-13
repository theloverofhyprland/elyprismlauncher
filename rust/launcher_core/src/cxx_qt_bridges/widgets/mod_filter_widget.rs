// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ModFilterWidget` — mirrors `launcher/ui/widgets/ModFilterWidget.h`.
//! Tab widget for filtering mods.

use cxx_qt_lib::{QString, QStringList, QList};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QTabWidget>);
        type QTabWidget;

        include!(<QList<ModPlatform::Category>>);
        type QListModPlatformCategory;

        include!(<ModPlatform::ModLoaderTypes>);
        type ModPlatformModLoaderTypes;

        include!(<ModPlatform::Side>);
        type ModPlatformSide;

        include!(<ModPlatform::IndexedVersionType>);
        type ModPlatformIndexedVersionType;

        include!(<Version>);
        type Version;

        include!(<QModelIndex>);
        type QModelIndex;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;

        include!("launcher/ui/widgets/ModFilterWidget.h");
        type ModFilterWidget;
        type MinecraftInstance;
        type Filter;
        type VersionProxyModel;
        type VersionList;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ModFilterWidgetRust = super::ModFilterWidgetRust;

        #[qinvokable]
        #[cxx_name = "getFilter"]
        fn get_filter(&self) -> Box<Filter>;

        #[qinvokable]
        #[cxx_name = "changed"]
        fn changed(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "setCategories"]
        fn set_categories(self: Pin<&mut Self>, categories: &QListModPlatformCategory);

        #[qsignal]
        fn filterChanged(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ModFilterWidgetRust {
    filter_changed: bool,
    categories: Vec<String>,
}

impl ffi::ModFilterWidgetRust {
    pub fn new(_instance: *mut ffi::MinecraftInstance, _extended: bool) -> Self {
        Self::default()
    }

    pub fn get_filter(&self) -> Box<ffi::Filter> {
        Box::new(ffi::Filter::default())
    }

    pub fn changed(&self) -> bool {
        self.filter_changed
    }

    pub fn set_categories(mut self: Pin<&mut Self>, _categories: &ffi::QListModPlatformCategory) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn filter_changed(mut self: Pin<&mut Self>) {
        self.as_mut().filter_changed = true;
    }
}