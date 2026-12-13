// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `CreateShortcutDialog` — mirrors `launcher/ui/dialogs/CreateShortcutDialog.h`.
//! Dialog for creating desktop shortcuts for instances.

use std::pin::Pin;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/dialogs/CreateShortcutDialog.h");
        type CreateShortcutDialog;
        type BaseInstance;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type CreateShortcutDialogRust = super::CreateShortcutDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "createShortcut"]
        fn create_shortcut(self: Pin<&mut Self>);

        #[qsignal]
        fn iconButtonClicked(self: Pin<&mut Self>);

        #[qsignal]
        fn overrideAccountCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn targetCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn worldTargetToggled(self: Pin<&mut Self>, checked: bool);

        #[qsignal]
        fn serverTargetToggled(self: Pin<&mut Self>, checked: bool);

        #[qsignal]
        fn worldSelectionBoxIndexChanged(self: Pin<&mut Self>, index: i32);

        #[qsignal]
        fn serverAddressBoxTextChanged(self: Pin<&mut Self>, text: &QString);
    }
}

#[derive(Default)]
pub struct CreateShortcutDialogRust {
    instance_id: String,
    icon_key: String,
    quick_join_supported: bool,
    override_account: bool,
    override_target: bool,
    target_world: bool,
    target_server: bool,
    selected_world_index: i32,
    server_address: String,
}

impl ffi::CreateShortcutDialogRust {
    pub fn new(instance: &ffi::BaseInstance) -> Self {
        Self {
            instance_id: instance.id().to_string(),
            icon_key: String::new(),
            quick_join_supported: false,
            override_account: false,
            override_target: false,
            target_world: false,
            target_server: false,
            selected_world_index: -1,
            server_address: String::new(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn create_shortcut(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_icon_button_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_override_account_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().override_account = state != 0;
        self.as_mut().state_changed();
    }

    pub fn on_target_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().override_target = state != 0;
        self.as_mut().state_changed();
    }

    pub fn on_world_target_toggled(mut self: Pin<&mut Self>, checked: bool) {
        self.as_mut().target_world = checked;
        self.as_mut().state_changed();
    }

    pub fn on_server_target_toggled(mut self: Pin<&mut Self>, checked: bool) {
        self.as_mut().target_server = checked;
        self.as_mut().state_changed();
    }

    pub fn on_world_selection_box_index_changed(mut self: Pin<&mut Self>, index: i32) {
        self.as_mut().selected_world_index = index;
        self.as_mut().state_changed();
    }

    pub fn on_server_address_box_text_changed(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().server_address = text.to_string();
        self.as_mut().state_changed();
    }

    fn state_changed(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
