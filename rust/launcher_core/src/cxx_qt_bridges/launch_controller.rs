// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LaunchController` — mirrors `launcher/LaunchController.h`.
//! Controls launching of Minecraft instances.

use std::pin::Pin;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QObject >);
        type QObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        // Forward declarations
        type BaseInstance;
        type AuthSession;
        type MinecraftTarget;
        type Task;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type LaunchController = super::LaunchControllerRust;

        // Signals
        #[qsignal]
        fn launchStarted(self: Pin<&mut Self>, instance: &BaseInstance);

        #[qsignal]
        fn launchFinished(self: Pin<&mut Self>, instance: &BaseInstance, exit_code: i32);

        #[qsignal]
        fn launchFailed(self: Pin<&mut Self>, instance: &BaseInstance, error: &QString);

        // Slots / invokables
        #[qinvokable]
        #[cxx_name = "launch"]
        fn launch(self: Pin<&mut Self>, instance: &BaseInstance, account: &AuthSession, target: &MinecraftTarget) -> Box<Task>;

        #[qinvokable]
        #[cxx_name = "cancelLaunch"]
        fn cancel_launch(self: Pin<&mut Self>, instance: &BaseInstance);

        #[qinvokable]
        #[cxx_name = "isInstanceRunning"]
        fn is_instance_running(&self, instance: &BaseInstance) -> bool;

        #[qinvokable]
        #[cxx_name = "getRunningInstances"]
        fn get_running_instances(&self) -> Vec<Box<BaseInstance>>;
    }

    #[derive(Debug, Clone)]
    struct AuthSession {
        username: QString,
        uuid: QString,
        access_token: QString,
    }

    #[derive(Debug, Clone)]
    struct MinecraftTarget {
        host: QString,
        port: i32,
    }

    #[derive(Debug, Clone)]
    struct Task {
        // Base task
    }
}

// Rust implementation
#[derive(Default)]
pub struct LaunchControllerRust {
    running_instances: Vec<String>,
}

impl ffi::LaunchController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn launch(mut self: Pin<&mut Self>, instance: &ffi::BaseInstance, _account: &ffi::AuthSession, _target: &ffi::MinecraftTarget) -> Box<ffi::Task> {
        let id = instance.id().to_string();
        self.as_mut().rust_mut().running_instances.push(id.clone());
        // Emit launchStarted
        Box::new(ffi::Task::default())
    }

    pub fn cancel_launch(mut self: Pin<&mut Self>, instance: &ffi::BaseInstance) {
        let id = instance.id().to_string();
        self.as_mut().rust_mut().running_instances.retain(|x| x != &id);
    }

    pub fn is_instance_running(&self, instance: &ffi::BaseInstance) -> bool {
        let id = instance.id().to_string();
        self.rust().running_instances.contains(&id)
    }

    pub fn get_running_instances(&self) -> Vec<Box<ffi::BaseInstance>> {
        Vec::new()
    }
}