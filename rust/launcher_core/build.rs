// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Build script for cxx-qt bridges in `ely_launcher_core`.
//! Only runs when the `cxx-qt` feature is enabled.

fn main() {
    if std::env::var("CARGO_FEATURE_CXX_QT").is_ok() {
        cxx_qt_build::CxxQtBuilder::new()
            .file("src/cxx_qt_bridges/base_instance.rs")
            .file("src/cxx_qt_bridges/instance_list.rs")
            .file("src/cxx_qt_bridges/instance_task.rs")
            .file("src/cxx_qt_bridges/launch_controller.rs")
            .file("src/cxx_qt_bridges/logged_process.rs")
            .file("src/cxx_qt_bridges/resource_download_task.rs")
            .file("src/cxx_qt_bridges/version_proxy_model.rs")
            .file("src/cxx_qt_bridges/recursive_fs_watcher.rs")
            .file("src/cxx_qt_bridges/application.rs")
            .file("src/cxx_qt_bridges/desktop_services.rs")
            .build();
    }
}