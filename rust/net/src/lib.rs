//! Rust port of `launcher/net/Mode.h` (namespace `Net`).
//!
//! The original header holds a single 5-line enum, so the port is
//! deliberately minimal: the same two variants, in the same order,
//! under a module named after the original namespace.

/// Selects whether the launcher's network code goes online or works locally.
/// Mirrors `Net::Mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// No network access: everything is served from local state.
    Offline,
    /// Normal operation: the network code may go online.
    Online,
}

impl Default for Mode {
    /// The C++ enum's first variant is `Offline`, so it is the zero-value here too.
    fn default() -> Self {
        Mode::Offline
    }
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mode::Offline => write!(f, "Offline"),
            Mode::Online => write!(f, "Online"),
        }
    }
}
