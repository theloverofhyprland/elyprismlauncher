// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

/// Mirrors `MessageLevel::Enum` from `launcher/MessageLevel.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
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

impl Default for MessageLevel {
    fn default() -> Self {
        MessageLevel::Info
    }
}

impl MessageLevel {
    pub fn is_valid(self) -> bool {
        self != MessageLevel::Unknown
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_lowercase().as_str() {
            "unknown" => Some(MessageLevel::Unknown),
            "stdout" => Some(MessageLevel::StdOut),
            "stderr" => Some(MessageLevel::StdErr),
            "launcher" => Some(MessageLevel::Launcher),
            "trace" => Some(MessageLevel::Trace),
            "debug" => Some(MessageLevel::Debug),
            "info" => Some(MessageLevel::Info),
            "message" => Some(MessageLevel::Message),
            "warning" => Some(MessageLevel::Warning),
            "error" => Some(MessageLevel::Error),
            "fatal" => Some(MessageLevel::Fatal),
            _ => None,
        }
    }

    pub fn from_qt_msg_type(msg_type: i32) -> Self {
        match msg_type {
            0 => MessageLevel::Debug,    // QtDebugMsg
            1 => MessageLevel::Info,     // QtInfoMsg
            2 => MessageLevel::Warning,  // QtWarningMsg
            3 => MessageLevel::Error,    // QtCriticalMsg
            4 => MessageLevel::Fatal,    // QtFatalMsg
            _ => MessageLevel::Unknown,
        }
    }

    pub fn take_from_line(line: &mut String) -> Option<Self> {
        // Format: [LEVEL] message
        if let Some(start) = line.find('[') {
            if let Some(end) = line[start..].find(']') {
                let level_str = &line[start + 1..start + end];
                if let Some(level) = Self::from_name(level_str) {
                    *line = line[start + end + 1..].trim_start().to_string();
                    return Some(level);
                }
            }
        }
        None
    }

    pub fn take_from_launcher_line(line: &mut String) -> Option<Self> {
        // Launcher log format: [timestamp] [LEVEL] message
        let parts: Vec<&str> = line.splitn(3, ']').collect();
        if parts.len() >= 3 {
            let level_part = parts[1].trim_start_matches('[').trim();
            if let Some(level) = Self::from_name(level_part) {
                *line = parts[2].trim_start().to_string();
                return Some(level);
            }
        }
        None
    }
}

impl fmt::Display for MessageLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MessageLevel::Unknown => write!(f, "Unknown"),
            MessageLevel::StdOut => write!(f, "StdOut"),
            MessageLevel::StdErr => write!(f, "StdErr"),
            MessageLevel::Launcher => write!(f, "Launcher"),
            MessageLevel::Trace => write!(f, "Trace"),
            MessageLevel::Debug => write!(f, "Debug"),
            MessageLevel::Info => write!(f, "Info"),
            MessageLevel::Message => write!(f, "Message"),
            MessageLevel::Warning => write!(f, "Warning"),
            MessageLevel::Error => write!(f, "Error"),
            MessageLevel::Fatal => write!(f, "Fatal"),
        }
    }
}

impl FromStr for MessageLevel {
    type Err = crate::exception::LauncherError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        Self::from_name(s).ok_or_else(|| crate::exception::LauncherError::Parse(format!("Unknown MessageLevel: {}", s)))
    }
}

impl From<MessageLevel> for i32 {
    fn from(level: MessageLevel) -> Self {
        level as i32
    }
}