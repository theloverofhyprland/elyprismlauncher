// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LoggedProcess` — mirrors `launcher/LoggedProcess.h`.
//! QProcess subclass with line-based logging.

use std::pin::Pin;
use cxx_qt_lib::{QString, QStringList, QStringDecoder};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QProcess >);
        type QProcess;

        include!(< QObject >);
        type QObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;

        include!("cxx-qt-lib/qstringdecoder.h");
        type QStringDecoder = cxx_qt_lib::QStringDecoder;

        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;

        // MessageLevel from MessageLevel.h
        #[cxx_name = "MessageLevel"]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(i32)]
        pub enum MessageLevel {
            Unknown = 0,
            StdOut = 1,
            StdErr = 2,
            Launcher = 3,
            Trace = 4,
            Debug = 5,
            Info = 6,
            Message = 7,
            Warning = 8,
            Error = 9,
            Fatal = 10,
        }

        #[cxx_name = "LoggedProcess"]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(i32)]
        pub enum State {
            NotRunning = 0,
            Starting = 1,
            FailedToStart = 2,
            Running = 3,
            Finished = 4,
            Crashed = 5,
            Aborted = 6,
        }
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QProcess]
        type LoggedProcess = super::LoggedProcessRust;

        // Properties
        #[qproperty(State, state)]
        #[qproperty(int, exitCode)]

        // Signals
        #[qsignal]
        fn log(self: Pin<&mut Self>, lines: &QStringList, level: i32);

        #[qsignal]
        fn stateChanged(self: Pin<&mut Self>, state: i32);

        // Slots / invokables
        #[qinvokable]
        #[cxx_name = "perform"]
        fn perform(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "kill"]
        fn kill(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "setDetachable"]
        fn set_detachable(self: Pin<&mut Self>, detachable: bool);
    }
}

// Rust implementation
#[derive(Default)]
pub struct LoggedProcessRust {
    state: ffi::State,
    exit_code: i32,
    killed: bool,
    aborting: bool,
    detachable: bool,
}

impl ffi::LoggedProcess {
    pub fn new() -> Self {
        Self {
            state: ffi::State::NotRunning,
            exit_code: 0,
            killed: false,
            aborting: false,
            detachable: false,
        }
    }

    pub fn state(&self) -> ffi::State {
        self.rust().state
    }

    pub fn exitCode(&self) -> i32 {
        self.rust().exit_code
    }

    pub fn set_detachable(mut self: Pin<&mut Self>, detachable: bool) {
        self.as_mut().rust_mut().detachable = detachable;
    }

    pub fn kill(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().killed = true;
        self.as_mut().rust_mut().aborting = true;
        // QProcess::kill() would be called here
    }

    pub fn perform(mut self: Pin<&mut Self>) {
        // Start the process
        self.as_mut().rust_mut().state = ffi::State::Starting;
        // ... process start logic
    }
}