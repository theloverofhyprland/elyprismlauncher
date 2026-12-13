// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/tools/` - External tools and profilers.
//! Types: BaseExternalTool, BaseProfiler, JVisualVM, JProfiler, GenericProfiler, MCEditTool.

pub mod base_external_tool;
pub mod base_profiler;
pub mod jvisualvm;
pub mod jprofiler;
pub mod generic_profiler;
pub mod mcedit_tool;

// Re-exports
pub use base_external_tool::*;
pub use base_profiler::*;
pub use jvisualvm::*;
pub use jprofiler::*;
pub use generic_profiler::*;
pub use mcedit_tool::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_name() {
        assert_eq!(JVisualVMFactory.name(), "VisualVM");
        assert_eq!(JProfilerFactory.name(), "JProfiler");
    }
}