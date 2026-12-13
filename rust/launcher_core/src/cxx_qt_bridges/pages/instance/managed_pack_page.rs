// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ManagedPackPage`, `GenericManagedPackPage`, `ModrinthManagedPackPage`, `FlameManagedPackPage` — mirrors `launcher/ui/pages/instance/ManagedPackPage.h`.
//! Instance managed pack page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QUrl};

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

        include!(<QUrl>);
        type QUrl = cxx_qt_lib::QUrl;

        include!("launcher/ui/pages/instance/ManagedPackPage.h");
        type ManagedPackPage;
        type GenericManagedPackPage;
        type ModrinthManagedPackPage;
        type FlameManagedPackPage;

        type InstanceWindow;
        type InstanceTask;
        type Task;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type ManagedPackPageRust = super::ManagedPackPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn shouldDisplay(&self) -> bool;

        #[qinvokable]
        fn openedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn apply(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        fn parseManagedPack(self: Pin<&mut Self>);

        #[qinvokable]
        fn url(&self) -> QString;

        #[qinvokable]
        fn setInstanceWindow(self: Pin<&mut Self>, window: *mut InstanceWindow);

        #[qinvokable]
        fn suggestVersion(self: Pin<&mut Self>);

        #[qinvokable]
        fn update(self: Pin<&mut Self>);

        #[qinvokable]
        fn updateFromFile(self: Pin<&mut Self>);

        #[qinvokable]
        fn setFailState(self: Pin<&mut Self>);

        #[qinvokable]
        fn runUpdateTask(self: Pin<&mut Self>, task: &InstanceTask) -> bool;

        #[qinvokable]
        fn updatePack(self: Pin<&mut Self>, url: &QUrl, version_id: &QString, version_name: &QString);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type GenericManagedPackPageRust = super::GenericManagedPackPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn shouldDisplay(&self) -> bool;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type ModrinthManagedPackPageRust = super::ModrinthManagedPackPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn shouldDisplay(&self) -> bool;

        #[qinvokable]
        fn parseManagedPack(self: Pin<&mut Self>);

        #[qinvokable]
        fn url(&self) -> QString;

        #[qinvokable]
        fn suggestVersion(self: Pin<&mut Self>);

        #[qinvokable]
        fn update(self: Pin<&mut Self>);

        #[qinvokable]
        fn updateFromFile(self: Pin<&mut Self>);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type FlameManagedPackPageRust = super::FlameManagedPackPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn shouldDisplay(&self) -> bool;

        #[qinvokable]
        fn parseManagedPack(self: Pin<&mut Self>);

        #[qinvokable]
        fn url(&self) -> QString;

        #[qinvokable]
        fn suggestVersion(self: Pin<&mut Self>);

        #[qinvokable]
        fn update(self: Pin<&mut Self>);

        #[qinvokable]
        fn updateFromFile(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ManagedPackPageRust {
    instance_id: String,
}

impl ffi::ManagedPackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Managed Pack".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("package")
    }

    pub fn helpPage(&self) -> QString {
        "managed-pack".into()
    }

    pub fn id(&self) -> QString {
        "managed_pack".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn openedImpl(self: Pin<&mut Self>) {
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn parseManagedPack(self: Pin<&mut Self>) {
    }

    pub fn url(&self) -> QString {
        QString::default()
    }

    pub fn setInstanceWindow(self: Pin<&mut Self>, _window: *mut ffi::InstanceWindow) {
    }

    pub fn suggestVersion(self: Pin<&mut Self>) {
    }

    pub fn update(self: Pin<&mut Self>) {
    }

    pub fn updateFromFile(self: Pin<&mut Self>) {
    }

    pub fn setFailState(self: Pin<&mut Self>) {
    }

    pub fn runUpdateTask(self: Pin<&mut Self>, _task: &ffi::InstanceTask) -> bool {
        true
    }

    pub fn updatePack(self: Pin<&mut Self>, _url: &QUrl, _version_id: &QString, _version_name: &QString) {
    }
}

#[derive(Default)]
pub struct GenericManagedPackPageRust {
    instance_id: String,
}

impl ffi::GenericManagedPackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Managed Pack".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("package")
    }

    pub fn helpPage(&self) -> QString {
        "managed-pack".into()
    }

    pub fn id(&self) -> QString {
        "managed_pack".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        false
    }
}

#[derive(Default)]
pub struct ModrinthManagedPackPageRust {
    instance_id: String,
}

impl ffi::ModrinthManagedPackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Modrinth Pack".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("modrinth")
    }

    pub fn helpPage(&self) -> QString {
        "modrinth-managed-pack".into()
    }

    pub fn id(&self) -> QString {
        "managed_pack".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn parseManagedPack(self: Pin<&mut Self>) {
    }

    pub fn url(&self) -> QString {
        QString::default()
    }

    pub fn suggestVersion(self: Pin<&mut Self>) {
    }

    pub fn update(self: Pin<&mut Self>) {
    }

    pub fn updateFromFile(self: Pin<&mut Self>) {
    }
}

#[derive(Default)]
pub struct FlameManagedPackPageRust {
    instance_id: String,
}

impl ffi::FlameManagedPackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "CurseForge Pack".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("curseforge")
    }

    pub fn helpPage(&self) -> QString {
        "curseforge-managed-pack".into()
    }

    pub fn id(&self) -> QString {
        "managed_pack".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn parseManagedPack(self: Pin<&mut Self>) {
    }

    pub fn url(&self) -> QString {
        QString::default()
    }

    pub fn suggestVersion(self: Pin<&mut Self>) {
    }

    pub fn update(self: Pin<&mut Self>) {
    }

    pub fn updateFromFile(self: Pin<&mut Self>) {
    }
}