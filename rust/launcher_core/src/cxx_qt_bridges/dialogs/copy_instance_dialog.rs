// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `CopyInstanceDialog` — mirrors `launcher/ui/dialogs/CopyInstanceDialog.h`.
//! Dialog for copying an instance with various options.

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

        include!("launcher/ui/dialogs/CopyInstanceDialog.h");
        type CopyInstanceDialog;
        type BaseInstance;
        type InstanceCopyPrefs;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type CopyInstanceDialogRust = super::CopyInstanceDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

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
        #[cxx_name = "getChosenOptions"]
        fn get_chosen_options(&self) -> Box<InstanceCopyPrefs>;

        #[qinvokable]
        #[cxx_name = "help"]
        fn help(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "updateDialogState"]
        fn update_dialog_state(self: Pin<&mut Self>);

        #[qsignal]
        fn iconButtonClicked(self: Pin<&mut Self>);

        #[qsignal]
        fn instNameTextChanged(self: Pin<&mut Self>, text: &QString);

        #[qsignal]
        fn selectAllCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn copySavesCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn keepPlaytimeCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn copyGameOptionsCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn copyResPacksCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn copyShaderPacksCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn copyServersCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn copyModsCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn copyScreenshotsCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn symbolicLinksCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn hardLinksCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn recursiveLinkCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn dontLinkSavesCheckboxChanged(self: Pin<&mut Self>, state: i32);

        #[qsignal]
        fn useCloneCheckboxChanged(self: Pin<&mut Self>, state: i32);
    }
}

#[derive(Default)]
pub struct CopyInstanceDialogRust {
    inst_name: String,
    inst_group: String,
    icon_key: String,
    original_instance_id: String,
    selected_options: InstanceCopyPrefsRust,
    clone_supported: bool,
    link_supported: bool,
}

#[derive(Default, Debug, Clone)]
pub struct InstanceCopyPrefsRust {
    copy_saves: bool,
    keep_playtime: bool,
    copy_game_options: bool,
    copy_resource_packs: bool,
    copy_shader_packs: bool,
    copy_servers: bool,
    copy_mods: bool,
    copy_screenshots: bool,
    symbolic_links: bool,
    hard_links: bool,
    recursive_link: bool,
    dont_link_saves: bool,
    use_clone: bool,
}

impl ffi::CopyInstanceDialogRust {
    pub fn new(original: &ffi::BaseInstance) -> Self {
        let mut this = Self::default();
        this.original_instance_id = original.id().to_string();
        this
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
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

    pub fn get_chosen_options(&self) -> Box<ffi::InstanceCopyPrefs> {
        Box::new(ffi::InstanceCopyPrefs::default())
    }

    pub fn help(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn update_dialog_state(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_icon_button_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_inst_name_text_changed(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().inst_name = text.to_string();
        self.as_mut().update_dialog_state();
    }

    pub fn on_select_all_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        let checked = state != 0;
        self.as_mut().check_all_checkboxes(checked);
    }

    pub fn on_copy_saves_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.copy_saves = state != 0;
        self.as_mut().update_select_all_checkbox();
    }

    pub fn on_keep_playtime_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.keep_playtime = state != 0;
        self.as_mut().update_select_all_checkbox();
    }

    pub fn on_copy_game_options_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.copy_game_options = state != 0;
        self.as_mut().update_select_all_checkbox();
    }

    pub fn on_copy_res_packs_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.copy_resource_packs = state != 0;
        self.as_mut().update_select_all_checkbox();
    }

    pub fn on_copy_shader_packs_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.copy_shader_packs = state != 0;
        self.as_mut().update_select_all_checkbox();
    }

    pub fn on_copy_servers_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.copy_servers = state != 0;
        self.as_mut().update_select_all_checkbox();
    }

    pub fn on_copy_mods_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.copy_mods = state != 0;
        self.as_mut().update_select_all_checkbox();
    }

    pub fn on_copy_screenshots_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.copy_screenshots = state != 0;
        self.as_mut().update_select_all_checkbox();
    }

    pub fn on_symbolic_links_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.symbolic_links = state != 0;
        self.as_mut().update_link_options();
    }

    pub fn on_hard_links_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.hard_links = state != 0;
        self.as_mut().update_link_options();
    }

    pub fn on_recursive_link_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.recursive_link = state != 0;
        self.as_mut().update_link_options();
    }

    pub fn on_dont_link_saves_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.dont_link_saves = state != 0;
        self.as_mut().update_link_options();
    }

    pub fn on_use_clone_checkbox_changed(mut self: Pin<&mut Self>, state: i32) {
        self.as_mut().selected_options.use_clone = state != 0;
        self.as_mut().update_use_clone_checkbox();
    }

    fn check_all_checkboxes(&mut self, checked: bool) {
        self.selected_options.copy_saves = checked;
        self.selected_options.keep_playtime = checked;
        self.selected_options.copy_game_options = checked;
        self.selected_options.copy_resource_packs = checked;
        self.selected_options.copy_shader_packs = checked;
        self.selected_options.copy_servers = checked;
        self.selected_options.copy_mods = checked;
        self.selected_options.copy_screenshots = checked;
        self.selected_options.symbolic_links = checked;
        self.selected_options.hard_links = checked;
        self.selected_options.recursive_link = checked;
        self.selected_options.dont_link_saves = checked;
        self.selected_options.use_clone = checked;
    }

    fn update_select_all_checkbox(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn update_use_clone_checkbox(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn update_link_options(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
