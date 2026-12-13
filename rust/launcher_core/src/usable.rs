// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `Usable` trait - marker for usable resources.

/// Marker trait for objects that can be "used" (launched, executed, etc.).
/// Mirrors `Usable` concept.
pub trait Usable {
    fn is_usable(&self) -> bool;
    fn use_error(&self) -> Option<String>;
}

impl<T> Usable for T where T: Default {
    fn is_usable(&self) -> bool { true }
    fn use_error(&self) -> Option<String> { None }
}