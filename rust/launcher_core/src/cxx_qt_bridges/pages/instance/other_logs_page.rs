// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `OtherLogsPage` — mirrors `launcher/ui/pages/instance/OtherLogsPage.h`.
//! Instance other logs page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qicon.h");
        type QIcon = cxx_qt_lib::QIcon;

        include!("launcher/ui/pages/instance/OtherLogsPage.h");
        type OtherLogsPage;

        include!("LogPage.h");
        type LogFormatProxyModel;
        type LogModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type OtherLogsPageRust = super::OtherLogsPageRust;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        fn openedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn closedImpl(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct OtherLogsPageRust {
    id: String,
    display_name: String,
    help_page: String,
}

impl ffi::OtherLogsPageRust {
    pub fn new(id: &QString, display_name: &QString, help_page: &QString) -> Self {
        Self {
            id: id.to_string(),
            display_name: display_name.to_string(),
            help_page: help_page.to_string(),
        }
    }

    pub fn id(&self) -> QString {
        self.id.clone().into()
    }

    pub fn displayName(&self) -> QString {
        self.display_name.clone().into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("log")
    }

    pub fn helpPage(&self) -> QString {
        self.help_page.clone().into()
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn openedImpl(self: Pin<&mut Self>) {
    }

    pub fn closedImpl(self: Pin<&mut Self>) {
    }
}