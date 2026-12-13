// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `NewInstanceDialog` — mirrors `launcher/ui/dialogs/NewInstanceDialog.h`.
//! Dialog for creating a new instance with wizard pages.

use std::pin::Pin;
use cxx_qt_lib::{QString, QList, QMap};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qlist.h");
        type QList_BasePage = cxx_qt_lib::QList<BasePage>;
        type QList_InstanceTask = cxx_qt_lib::QList<InstanceTask>;

        include!("cxx-qt-lib/qmap.h");
        type QMap_QString_QString = cxx_qt_lib::QMap<QString, QString>;

        include!("launcher/ui/dialogs/NewInstanceDialog.h");
        type NewInstanceDialog;
        type PageContainer;
        type QDialogButtonBox;
        type ImportPage;
        type FlamePage;
        type InstanceTask;
        type BasePage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type NewInstanceDialogRust = super::NewInstanceDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "updateDialogState"]
        fn update_dialog_state(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "setSuggestedPack"]
        fn set_suggested_pack(self: Pin<&mut Self>, name: &QString, version: &QString, task: &InstanceTask);

        #[qinvokable]
        #[cxx_name = "setSuggestedIconFromFile"]
        fn set_suggested_icon_from_file(self: Pin<&mut Self>, path: &QString, name: &QString);

        #[qinvokable]
        #[cxx_name = "setSuggestedIcon"]
        fn set_suggested_icon(self: Pin<&mut Self>, key: &QString);

        #[qinvokable]
        #[cxx_name = "extractTask"]
        fn extract_task(self: Pin<&mut Self>) -> Box<InstanceTask>;

        #[qinvokable]
        #[cxx_name = "dialogTitle"]
        fn dialog_title(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "getPages"]
        fn get_pages(&self) -> QList_BasePage;

        #[qinvokable]
        #[cxx_name = "instName"]
        fn inst_name(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "instGroup"]
        fn inst_group(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "iconKey"]
        fn icon_key(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "accept"]
        fn accept(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "reject"]
        fn reject(self: Pin<&mut Self>);

        #[qsignal]
        fn iconButtonClicked(self: Pin<&mut Self>);

        #[qsignal]
        fn instNameTextChanged(self: Pin<&mut Self>, text: &QString);

        #[qsignal]
        fn selectedPageChanged(self: Pin<&mut Self>, previous: &BasePage, selected: &BasePage);
    }
}

#[derive(Default)]
pub struct NewInstanceDialogRust {
    initial_group: String,
    url: String,
    extra_info: Vec<(String, String)>,
    inst_name: String,
    inst_group: String,
    icon_key: String,
    container_pages: Vec<String>,
    creation_task: Option<Box<ffi::InstanceTask>>,
    import_icon: bool,
    import_icon_path: String,
    import_icon_name: String,
    import_version: String,
    search_term: String,
}

impl ffi::NewInstanceDialogRust {
    pub fn new(initial_group: &QString, url: &QString, extra_info: &ffi::QMap_QString_QString) -> Self {
        let mut info_vec = Vec::new();
        for i in 0..extra_info.size() {
            if let (Some(key), Some(value)) = (extra_info.key(i), extra_info.value(i)) {
                info_vec.push((key.to_string(), value.to_string()));
            }
        }
        Self {
            initial_group: initial_group.to_string(),
            url: url.to_string(),
            extra_info: info_vec,
            inst_group: initial_group.to_string(),
            ..Default::default()
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn update_dialog_state(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_suggested_pack(mut self: Pin<&mut Self>, name: &QString, version: &QString, _task: &ffi::InstanceTask) {
        self.as_mut().inst_name = name.to_string();
        self.as_mut().import_version = version.to_string();
    }

    pub fn set_suggested_icon_from_file(mut self: Pin<&mut Self>, path: &QString, name: &QString) {
        self.as_mut().import_icon = true;
        self.as_mut().import_icon_path = path.to_string();
        self.as_mut().import_icon_name = name.to_string();
    }

    pub fn set_suggested_icon(mut self: Pin<&mut Self>, key: &QString) {
        self.as_mut().icon_key = key.to_string();
    }

    pub fn extract_task(mut self: Pin<&mut Self>) -> Box<ffi::InstanceTask> {
        self.as_mut().creation_task.take().unwrap_or_default()
    }

    pub fn dialog_title(&self) -> QString {
        QString::from("Create New Instance")
    }

    pub fn get_pages(&self) -> ffi::QList_BasePage {
        ffi::QList_BasePage::default()
    }

    pub fn inst_name(&self) -> QString {
        QString::from(&self.inst_name)
    }

    pub fn inst_group(&self) -> QString {
        QString::from(&self.inst_group)
    }

    pub fn icon_key(&self) -> QString {
        QString::from(&self.icon_key)
    }

    pub fn accept(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn reject(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_icon_button_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_inst_name_text_changed(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().inst_name = text.to_string();
        self.as_mut().update_dialog_state();
    }

    pub fn on_selected_page_changed(mut self: Pin<&mut Self>, _previous: &ffi::BasePage, _selected: &ffi::BasePage) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn import_icon_now(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
