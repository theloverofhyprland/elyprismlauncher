// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/AssertHelpers.h`.
//!
//! C++: `#define ASSERT_NEVER(cond) (Q_ASSERT((cond) == false), (cond))` —
//! asserts in debug builds that the condition is false, but **returns the
//! condition** so release builds keep behaving exactly as before.

/// Mirrors `ASSERT_NEVER(cond)`.
///
/// In debug builds panics if `cond` is true; in release builds this is a
/// no-op. Always returns `cond`, so callers can do
/// `if assert_never(unreachable) { ... }` like the C++ macro.
#[inline]
pub fn assert_never(cond: bool) -> bool {
    debug_assert!(!cond, "ASSERT_NEVER condition was true");
    cond
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_false_without_panic() {
        // The `true` path panics in debug builds (as Q_ASSERT does in the
        // C++ debug macro), so only the false path is testable here.
        assert!(!assert_never(false));
    }
}
