// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `JavaCommon` namespace from `launcher/JavaCommon.h/cpp`.
//! JVM argument validation logic. UI dialogs deferred to Phase 3 (cxx-qt).

use regex::Regex;
use lazy_static::lazy_static;

/// Java checker result validity. Mirrors `JavaChecker::Result::Validity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum JavaValidity {
    Valid = 0,
    Invalid = 1,
    NotFound = 2,
}

/// Java checker result. Mirrors `JavaChecker::Result`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JavaCheckResult {
    pub validity: JavaValidity,
    pub real_platform: String,
    pub java_version: String,
    pub java_vendor: String,
    pub error_log: String,
    pub requires_perm_gen: bool,
}

impl JavaCheckResult {
    pub fn is_valid(&self) -> bool {
        self.validity == JavaValidity::Valid
    }
}

lazy_static! {
    static ref MEM_REGEX: Regex = Regex::new(r"-Xm[sx]").unwrap();
    static ref VERSION_REGEX: Regex = Regex::new(r"-version:.*").unwrap();
}

/// Validate JVM arguments. Mirrors `JavaCommon::checkJVMArgs`.
/// Returns (is_valid, warning_message).
pub fn check_jvm_args(args: &str) -> (bool, Option<String>) {
    // Check for manual memory settings
    if args.contains("-XX:PermSize=")
        || MEM_REGEX.is_match(args)
        || args.contains("-XX-MaxHeapSize")
        || args.contains("-XX:InitialHeapSize")
    {
        let warning = "You tried to manually set a JVM memory option (using \"-XX:PermSize\", \"-XX-MaxHeapSize\", \"-XX:InitialHeapSize\", \"-Xmx\" or \"-Xms\").\nThere are dedicated boxes for these in the settings (Java tab, in the Memory group at the top).\nThis message will be displayed until you remove them from the JVM arguments.";
        return (false, Some(warning.to_string()));
    }

    // Check for -version: argument
    if VERSION_REGEX.is_match(args) {
        let warning = "You tried to pass required Java version argument to the JVM (using \"-version:xxx\"). This is not safe and will not be allowed.\nThis message will be displayed until you remove this from the JVM arguments.";
        return (false, Some(warning.to_string()));
    }

    (true, None)
}

/// Test check state. Mirrors `JavaCommon::TestCheck` (data only, no QObject).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TestCheckData {
    pub parent: String, // Widget reference in C++
    pub path: String,
    pub args: String,
    pub min_mem: i32,
    pub max_mem: i32,
    pub perm_gen: i32,
}

impl TestCheckData {
    pub fn new(parent: String, path: String, args: String, min_mem: i32, max_mem: i32, perm_gen: i32) -> Self {
        Self {
            parent,
            path,
            args,
            min_mem,
            max_mem,
            perm_gen,
        }
    }
}

/// Test check result. Mirrors the outcome of `TestCheck::run`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestCheckResult {
    Success(JavaCheckResult),
    InvalidArgs(String),
    InvalidBinary(JavaCheckResult),
    CheckNotFound,
}

/// Run test check logic (pure logic, no UI). Mirrors `TestCheck::run`.
pub fn run_test_check(data: &TestCheckData, checker_available: bool, check_fn: impl FnOnce(&str, &str, i32, i32, i32, i32) -> JavaCheckResult) -> TestCheckResult {
    // Validate JVM args
    let (valid, warning) = check_jvm_args(&data.args);
    if !valid {
        return TestCheckResult::InvalidArgs(warning.unwrap_or_default());
    }

    if !checker_available {
        return TestCheckResult::CheckNotFound;
    }

    // First check: binary without args
    let result = check_fn(&data.path, "", 0, 0, 0, 0);
    if !result.is_valid() {
        return TestCheckResult::InvalidBinary(result);
    }

    // Second check: with args and memory
    let perm_gen = if result.requires_perm_gen { data.perm_gen } else { 0 };
    let result = check_fn(&data.path, &data.args, data.max_mem, data.max_mem, perm_gen, 0);
    if result.is_valid() {
        TestCheckResult::Success(result)
    } else {
        TestCheckResult::InvalidArgs(result.error_log)
    }
}

/// Java was OK message builder. Mirrors `JavaCommon::javaWasOk` (message only).
pub fn java_was_ok_message(result: &JavaCheckResult) -> String {
    let mut text = format!(
        "Java test succeeded!\nPlatform: {}\nJava version: {}\nJava vendor: {}",
        result.real_platform, result.java_version, result.java_vendor
    );
    if !result.error_log.is_empty() {
        text.push_str(&format!("\nWarnings:\n{}", result.error_log.replace('\n', "\n")));
    }
    text
}

/// Java args were bad message builder. Mirrors `JavaCommon::javaArgsWereBad`.
pub fn java_args_were_bad_message(result: &JavaCheckResult) -> String {
    format!(
        "The specified Java binary didn't work with the arguments you provided:\n{}",
        result.error_log.replace('\n', "\n")
    )
}

/// Java binary was bad message builder. Mirrors `JavaCommon::javaBinaryWasBad`.
pub fn java_binary_was_bad_message() -> String {
    "The specified Java binary didn't work.\nYou should press 'Detect', or set the path to the Java executable.".to_string()
}

/// Java checker not found message builder. Mirrors `JavaCommon::javaCheckNotFound`.
pub fn java_check_not_found_message() -> String {
    "Java checker library could not be found. Please check your installation.".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_jvm_args_valid() {
        let (valid, _) = check_jvm_args("-Djava.library.path=/path");
        assert!(valid);
    }

    #[test]
    fn test_check_jvm_args_xmx() {
        let (valid, msg) = check_jvm_args("-Xmx2G");
        assert!(!valid);
        assert!(msg.is_some());
    }

    #[test]
    fn test_check_jvm_args_xms() {
        let (valid, _) = check_jvm_args("-Xms1G");
        assert!(!valid);
    }

    #[test]
    fn test_check_jvm_args_permsize() {
        let (valid, _) = check_jvm_args("-XX:PermSize=256m");
        assert!(!valid);
    }

    #[test]
    fn test_check_jvm_args_version() {
        let (valid, _) = check_jvm_args("-version:1.8");
        assert!(!valid);
    }

    #[test]
    fn test_test_check_data() {
        let data = TestCheckData::new("parent".to_string(), "/usr/bin/java".to_string(), "-Xmx2G".to_string(), 1024, 2048, 256);
        assert_eq!(data.path, "/usr/bin/java");
        assert_eq!(data.max_mem, 2048);
    }
}