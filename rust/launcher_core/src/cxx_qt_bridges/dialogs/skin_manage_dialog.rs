// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `SkinManageDialog` — mirrors `launcher/ui/dialogs/skins/SkinManageDialog.h`.
//! Dialog for managing player skins and capes.

use std::pin::Pin;
use cxx_qt_lib::{QString, QList, QHash};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QItemSelection>);
        type QItemSelection;

        include!(<QModelIndex>);
        type QModelIndex;

        include!(<QPoint>);
        type QPoint;

        include!(<QResizeEvent>);
        type QResizeEvent;

        include!(<QEvent>);
        type QEvent;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qlist.h");
        type QList_QString = cxx_qt_lib::QList<QString>;
        type QList_QImage = cxx_qt_lib::QList<QImage>;

        include!("cxx-qt-lib/qhash.h");
        type QHash_QString_QImage = cxx_qt_lib::QHash<QString, QImage>;
        type QHash_QString_Int = cxx_qt_lib::QHash<QString, i32>;

        include!("launcher/ui/dialogs/skins/SkinManageDialog.h");
        type SkinManageDialog;
        type MinecraftAccountPtr;
        type SkinModel;
        type SkinList;
        type SkinOpenGLWindow;
        type QLabel;
        type QImage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type SkinManageDialogRust = super::SkinManageDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "getSelectedSkin"]
        fn get_selected_skin(&self) -> Box<SkinModel>;

        #[qinvokable]
        #[cxx_name = "capes"]
        fn capes(&self) -> QHash_QString_QImage;

        #[qsignal]
        fn selectionChanged(self: Pin<&mut Self>, selected: &QItemSelection, deselected: &QItemSelection);

        #[qsignal]
        fn activated(self: Pin<&mut Self>, index: &QModelIndex);

        #[qsignal]
        fn delayedScroll(self: Pin<&mut Self>, index: &QModelIndex);

        #[qsignal]
        fn onOpenDirBtnClicked(self: Pin<&mut Self>);

        #[qsignal]
        fn onFileBtnClicked(self: Pin<&mut Self>);

        #[qsignal]
        fn onUrlBtnClicked(self: Pin<&mut Self>);

        #[qsignal]
        fn onUserBtnClicked(self: Pin<&mut Self>);

        #[qsignal]
        fn onAccept(self: Pin<&mut Self>);

        #[qsignal]
        fn onCapeComboCurrentIndexChanged(self: Pin<&mut Self>, index: i32);

        #[qsignal]
        fn onSteveBtnToggled(self: Pin<&mut Self>, checked: bool);

        #[qsignal]
        fn onResetBtnClicked(self: Pin<&mut Self>);

        #[qsignal]
        fn showContextMenu(self: Pin<&mut Self>, pos: &QPoint);

        #[qsignal]
        fn onActionRenameSkinTriggered(self: Pin<&mut Self>, checked: bool);

        #[qsignal]
        fn onActionDeleteSkinTriggered(self: Pin<&mut Self>, checked: bool);

        #[qsignal]
        fn eventFilter(self: Pin<&mut Self>, obj: &QObject, ev: &QEvent) -> bool;
    }
}

#[derive(Default)]
pub struct SkinManageDialogRust {
    account: Option<Box<ffi::MinecraftAccountPtr>>,
    selected_skin_key: String,
    capes: Vec<(String, Box<ffi::QImage>)>,
    capes_idx: Vec<(String, i32)>,
    skin_preview: Option<Box<ffi::SkinOpenGLWindow>>,
    skin_preview_label: Option<Box<ffi::QLabel>>,
    skin_list: Option<Box<ffi::SkinList>>,
}

impl ffi::SkinManageDialogRust {
    pub fn new(account: &ffi::MinecraftAccountPtr) -> Self {
        Self {
            account: Some(Box::new(account.clone())),
            ..Default::default()
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn get_selected_skin(&self) -> Box<ffi::SkinModel> {
        Box::new(ffi::SkinModel::default())
    }

    pub fn capes(&self) -> ffi::QHash_QString_QImage {
        ffi::QHash_QString_QImage::default()
    }

    pub fn on_selection_changed(mut self: Pin<&mut Self>, _selected: &ffi::QItemSelection, _deselected: &ffi::QItemSelection) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_activated(mut self: Pin<&mut Self>, _index: &ffi::QModelIndex) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_delayed_scroll(mut self: Pin<&mut Self>, _index: &ffi::QModelIndex) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_open_dir_btn_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_file_btn_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_url_btn_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_user_btn_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_accept(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_cape_combo_current_index_changed(mut self: Pin<&mut Self>, _index: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_steve_btn_toggled(mut self: Pin<&mut Self>, _checked: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_reset_btn_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_show_context_menu(mut self: Pin<&mut Self>, _pos: &ffi::QPoint) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_action_rename_skin_triggered(mut self: Pin<&mut Self>, _checked: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_action_delete_skin_triggered(mut self: Pin<&mut Self>, _checked: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_event_filter(mut self: Pin<&mut Self>, _obj: &ffi::QObject, _ev: &ffi::QEvent) -> bool {
        false
    }

    fn setup_capes(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn resize_event(&mut self, _event: &ffi::QResizeEvent) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
