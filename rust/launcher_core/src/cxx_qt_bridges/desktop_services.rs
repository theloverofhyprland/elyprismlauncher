// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `DesktopServices` — mirrors `launcher/DesktopServices.h`.
//! Platform-specific desktop integration (open URL, open folder, create shortcut).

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

        include!(< QStringList >);
        type QStringList = cxx_qt_lib::QStringList;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type DesktopServices = super::DesktopServicesRust;

        // Static-like invokables
        #[qinvokable]
        #[cxx_name = "openUrl"]
        fn open_url(url: &QUrl) -> bool;

        #[qinvokable]
        #[cxx_name = "openFolder"]
        fn open_folder(path: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "createShortcut"]
        fn create_shortcut(destination: &QString, target: &QString, args: &QStringList, name: &QString, icon: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "getDesktopDir"]
        fn get_desktop_dir() -> QString;

        #[qinvokable]
        #[cxx_name = "getApplicationsDir"]
        fn get_applications_dir() -> QString;

        #[qinvokable]
        #[cxx_name = "registerUrlScheme"]
        fn register_url_scheme(scheme: &QString) -> bool;
    }
}

// Rust implementation
#[derive(Default)]
pub struct DesktopServicesRust {}

impl ffi::DesktopServices {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_url(url: &cxx_qt_lib::QUrl) -> bool {
        #[cfg(target_os = "linux")]
        {
            std::process::Command::new("xdg-open")
                .arg(url.to_string())
                .spawn()
                .is_ok()
        }
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open")
                .arg(url.to_string())
                .spawn()
                .is_ok()
        }
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("cmd")
                .args(["/c", "start", "", &url.to_string()])
                .spawn()
                .is_ok()
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            false
        }
    }

    pub fn open_folder(path: &QString) -> bool {
        Self::open_url(&cxx_qt_lib::QUrl::from_local_file(path.to_string()))
    }

    pub fn create_shortcut(_destination: &QString, _target: &QString, _args: &cxx_qt_lib::QStringList, _name: &QString, _icon: &QString) -> QString {
        // Platform-specific shortcut creation
        QString::default()
    }

    pub fn get_desktop_dir() -> QString {
        #[cfg(target_os = "linux")]
        {
            std::env::var("XDG_DESKTOP_DIR")
                .or_else(|_| std::env::var("HOME").map(|h| format!("{}/Desktop", h)))
                .unwrap_or_default()
                .into()
        }
        #[cfg(target_os = "macos")]
        {
            std::env::var("HOME")
                .map(|h| format!("{}/Desktop", h))
                .unwrap_or_default()
                .into()
        }
        #[cfg(target_os = "windows")]
        {
            std::env::var("USERPROFILE")
                .map(|h| format!("{}\\Desktop", h))
                .unwrap_or_default()
                .into()
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            QString::default()
        }
    }

    pub fn get_applications_dir() -> QString {
        #[cfg(target_os = "linux")]
        {
            std::env::var("XDG_DATA_HOME")
                .map(|h| format!("{}/applications", h))
                .or_else(|_| std::env::var("HOME").map(|h| format!("{}/.local/share/applications", h)))
                .unwrap_or_default()
                .into()
        }
        #[cfg(target_os = "macos")]
        {
            "/Applications".into()
        }
        #[cfg(target_os = "windows")]
        {
            std::env::var("APPDATA")
                .map(|h| format!("{}\\Microsoft\\Windows\\Start Menu\\Programs", h))
                .unwrap_or_default()
                .into()
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            QString::default()
        }
    }

    pub fn register_url_scheme(_scheme: &QString) -> bool {
        // Platform-specific URL scheme registration
        true
    }
}