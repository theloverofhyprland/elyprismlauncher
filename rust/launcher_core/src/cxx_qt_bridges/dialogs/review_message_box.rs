// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ReviewMessageBox` — mirrors `launcher/ui/dialogs/ReviewMessageBox.h`.
//! Dialog for reviewing resources before download/update.

use std::pin::Pin;
use cxx_qt_lib::{QString, QList};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QTreeWidgetItem>);
        type QTreeWidgetItem;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qlist.h");
        type QList_QString = cxx_qt_lib::QList<QString>;

        include!("launcher/ui/dialogs/ReviewMessageBox.h");
        type ReviewMessageBox;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ReviewMessageBoxRust = super::ReviewMessageBoxRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "create"]
        fn create(parent: &QWidget, title: &QString, icon: &QString) -> Box<ReviewMessageBox>;

        #[qinvokable]
        #[cxx_name = "appendResource"]
        fn append_resource(self: Pin<&mut Self>, info: &ResourceInformation);

        #[qinvokable]
        #[cxx_name = "deselectedResources"]
        fn deselected_resources(&self) -> QList_QString;

        #[qinvokable]
        #[cxx_name = "retranslateUi"]
        fn retranslate_ui(self: Pin<&mut Self>, resources_name: &QString);

        #[qsignal]
        fn onToggleDepsButtonClicked(self: Pin<&mut Self>);
    }

    #[derive(Debug, Clone)]
    struct ResourceInformation {
        name: QString,
        filename: QString,
        provider: QString,
        required_by: QList_QString,
        version_type: QString,
        enabled: bool,
    }
}

#[derive(Default)]
pub struct ReviewMessageBoxRust {
    title: String,
    icon: String,
    deps: Vec<Box<ffi::QTreeWidgetItem>>,
    deps_checked: bool,
}

impl ffi::ReviewMessageBoxRust {
    pub fn new(parent: &ffi::QWidget, title: &QString, icon: &QString) -> Self {
        Self {
            title: title.to_string(),
            icon: icon.to_string(),
            deps: Vec::new(),
            deps_checked: true,
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn create(parent: &ffi::QWidget, title: &QString, icon: &QString) -> Box<ffi::ReviewMessageBox> {
        Box::new(ffi::ReviewMessageBox::default())
    }

    pub fn append_resource(mut self: Pin<&mut Self>, info: &ffi::ResourceInformation) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn deselected_resources(&self) -> ffi::QList_QString {
        ffi::QList_QString::default()
    }

    pub fn retranslate_ui(mut self: Pin<&mut Self>, _resources_name: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_toggle_deps_button_clicked(mut self: Pin<&mut Self>) {
        self.as_mut().deps_checked = !self.deps_checked;
    }
}
