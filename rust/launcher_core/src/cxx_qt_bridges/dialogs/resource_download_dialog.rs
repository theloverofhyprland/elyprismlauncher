// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ResourceDownloadDialog` — mirrors `launcher/ui/dialogs/ResourceDownloadDialog.h`.
//! Base dialog for downloading resources (mods, resource packs, etc.).

use std::pin::Pin;
use cxx_qt_lib::{QString, QList};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QDialogButtonBox>);
        type QDialogButtonBox;

        include!(<QVBoxLayout>);
        type QVBoxLayout;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qlist.h");
        type QList_DownloadTaskPtr = cxx_qt_lib::QList<ResourceDownloadTaskPtr>;

        include!("launcher/ui/dialogs/ResourceDownloadDialog.h");
        type ResourceDownloadDialog;
        type ResourceDownloadTaskPtr;
        type ResourceFolderModel;
        type BaseInstance;
        type ModFolderModel;
        type ResourcePackFolderModel;
        type TexturePackFolderModel;
        type ShaderPackFolderModel;
        type DataPackFolderModel;
        type BasePage;
        type PageContainer;
        type Metadata_ModStruct;
        type GetModDependenciesTaskPtr;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ResourceDownloadDialogRust = super::ResourceDownloadDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "initializeContainer"]
        fn initialize_container(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "connectButtons"]
        fn connect_buttons(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "resourcesString"]
        fn resources_string(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "dialogTitle"]
        fn dialog_title(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "selectPage"]
        fn select_page(self: Pin<&mut Self>, page_id: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "selectedPage"]
        fn selected_page(&self) -> Box<ResourcePage>;

        #[qinvokable]
        #[cxx_name = "addResource"]
        fn add_resource(self: Pin<&mut Self>, indexed_pack: &IndexedPack, indexed_version: &IndexedVersion, download_reason: &QString);

        #[qinvokable]
        #[cxx_name = "removeResource"]
        fn remove_resource(self: Pin<&mut Self>, resource_id: &QString);

        #[qinvokable]
        #[cxx_name = "getTasks"]
        fn get_tasks(&self) -> QList_DownloadTaskPtr;

        #[qinvokable]
        #[cxx_name = "getBaseModel"]
        fn get_base_model(&self) -> Box<ResourceFolderModel>;

        #[qinvokable]
        #[cxx_name = "setResourceMetadata"]
        fn set_resource_metadata(self: Pin<&mut Self>, meta: &Metadata_ModStruct);

        #[qinvokable]
        #[cxx_name = "accept"]
        fn accept(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "reject"]
        fn reject(self: Pin<&mut Self>);

        #[qsignal]
        fn selectedPageChanged(self: Pin<&mut Self>, previous: &BasePage, selected: &BasePage);

        #[qsignal]
        fn confirm(self: Pin<&mut Self>);

        #[qsignal]
        fn setButtonStatus(self: Pin<&mut Self>);
    }

    type IndexedPack;
    type IndexedVersion;
    type ResourcePage;
}

#[derive(Default)]
pub struct ResourceDownloadDialogRust {
    base_model: Option<Box<ffi::ResourceFolderModel>>,
    container: Option<Box<ffi::PageContainer>>,
    buttons: Option<Box<ffi::QDialogButtonBox>>,
    suppress_initial_search: bool,
}

impl ffi::ResourceDownloadDialogRust {
    pub fn new(base_model: &ffi::ResourceFolderModel, suppress_initial_search: bool) -> Self {
        Self {
            base_model: Some(Box::new(base_model.clone())),
            suppress_initial_search,
            ..Default::default()
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn initialize_container(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn connect_buttons(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn resources_string(&self) -> QString {
        QString::from("resources")
    }

    pub fn dialog_title(&self) -> QString {
        QString::from("Download resources")
    }

    pub fn select_page(mut self: Pin<&mut Self>, _page_id: &QString) -> bool {
        false
    }

    pub fn selected_page(&self) -> Box<ffi::ResourcePage> {
        Box::new(ffi::ResourcePage::default())
    }

    pub fn add_resource(mut self: Pin<&mut Self>, _indexed_pack: &ffi::IndexedPack, _indexed_version: &ffi::IndexedVersion, _download_reason: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn remove_resource(mut self: Pin<&mut Self>, _resource_id: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn get_tasks(&self) -> ffi::QList_DownloadTaskPtr {
        ffi::QList_DownloadTaskPtr::default()
    }

    pub fn get_base_model(&self) -> Box<ffi::ResourceFolderModel> {
        self.base_model.clone().unwrap_or_default()
    }

    pub fn set_resource_metadata(mut self: Pin<&mut Self>, _meta: &ffi::Metadata_ModStruct) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn accept(mut self: Pin<&mut Self>) {
        self.as_mut().confirm();
    }

    pub fn reject(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_selected_page_changed(mut self: Pin<&mut Self>, _previous: &ffi::BasePage, _selected: &ffi::BasePage) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_confirm(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_set_button_status(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn geometry_save_key(&self) -> QString {
        QString::from("")
    }

    fn get_mod_dependencies_task(&self) -> Option<Box<ffi::GetModDependenciesTaskPtr>> {
        None
    }
}
