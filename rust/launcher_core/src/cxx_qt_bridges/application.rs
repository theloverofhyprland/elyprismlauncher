// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `Application` — mirrors `launcher/Application.h`.
//! Main application singleton with global state.

use std::pin::Pin;
use cxx_qt_lib::{QString, QUrl};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QObject >);
        type QObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;

        include!(< QNetworkAccessManager >);
        type QNetworkAccessManager;

        include!(< QSettings >);
        type QSettings;

        // Forward declarations
        type SettingsObject;
        type InstanceList;
        type BaseInstance;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type Application = super::ApplicationRust;

        // Properties
        #[qproperty(QString, desktopFileName)]
        #[qproperty(QString, launcherAppBinaryName)]
        #[qproperty(QString, loginCallbackUrl)]
        #[qproperty(bool, portable)]

        // Signals
        #[qsignal]
        fn oauthReplyReceived(self: Pin<&mut Self>, url: &QUrl);

        #[qsignal]
        fn aboutToQuit(self: Pin<&mut Self>);

        // Static-like invokables (singleton access)
        #[qinvokable]
        #[cxx_name = "instance"]
        fn instance() -> Box<Application>;

        #[qinvokable]
        #[cxx_name = "settings"]
        fn settings(&self) -> Box<SettingsObject>;

        #[qinvokable]
        #[cxx_name = "network"]
        fn network(&self) -> Box<QNetworkAccessManager>;

        #[qinvokable]
        #[cxx_name = "instanceList"]
        fn instance_list(&self) -> Box<InstanceList>;

        #[qinvokable]
        #[cxx_name = "getMSAClientID"]
        fn get_msa_client_id(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "isPortable"]
        fn is_portable(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "desktopFileName"]
        fn desktop_file_name(&self) -> QString;
    }
}

// Rust implementation
#[derive(Default)]
pub struct ApplicationRust {
    desktop_file_name: String,
    launcher_app_binary_name: String,
    login_callback_url: String,
    portable: bool,
}

impl ffi::Application {
    pub fn new() -> Self {
        Self {
            desktop_file_name: "prismlauncher.desktop".to_string(),
            launcher_app_binary_name: "prismlauncher".to_string(),
            login_callback_url: "https://login.microsoftonline.com/common/oauth2/nativeclient".to_string(),
            portable: false,
        }
    }

    pub fn instance() -> Box<ffi::Application> {
        Box::new(ffi::Application::default())
    }

    pub fn settings(&self) -> Box<ffi::SettingsObject> {
        Box::new(ffi::SettingsObject::default())
    }

    pub fn network(&self) -> Box<ffi::QNetworkAccessManager> {
        Box::new(ffi::QNetworkAccessManager::default())
    }

    pub fn instance_list(&self) -> Box<ffi::InstanceList> {
        Box::new(ffi::InstanceList::default())
    }

    pub fn get_msa_client_id(&self) -> QString {
        "default_client_id".into()
    }

    pub fn is_portable(&self) -> bool {
        self.rust().portable
    }

    pub fn desktop_file_name(&self) -> QString {
        self.rust().desktop_file_name.clone().into()
    }
}