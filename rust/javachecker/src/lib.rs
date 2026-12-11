// SPDX-License-Identifier: GPL-3.0-only

//! Port of the stdout-interpretation half of `launcher/java/JavaChecker.cpp`.
//!
//! The QProcess/timer machinery stays in C++; this crate covers `finished()`
//! from "we have stdout/exit status" onwards, including the bedrock-linux
//! garbage workaround (GH-4125).

/// Mirrors `Result::Validity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Validity {
    Errored,
    ReturnedInvalidData,
    Valid,
}

/// Mirrors `JavaChecker::Result` (the fields set by the interpretation).
#[derive(Debug, Clone, PartialEq)]
pub struct Result {
    pub validity: Validity,
    pub is_64bit: bool,
    /// Mirrors `mojangPlatform` — "64" or "32".
    pub mojang_platform: &'static str,
    /// Mirrors `realPlatform` — the raw `os.arch` value.
    pub real_platform: String,
    pub java_version: String,
    pub java_vendor: String,
    pub out_log: String,
    pub error_log: String,
}

/// Mirrors the key=value scan over stdout: trims lines, drops the bedrock
/// `/bedrock/strata` garbage, keeps only well-formed `k=v` pairs.
pub fn parse_key_values(stdout: &str) -> Vec<(&str, &str)> {
    let mut results = Vec::new();
    for line in stdout.split('\n') {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        // NOTE: workaround for GH-4125, where garbage is getting printed
        // into stdout on bedrock linux.
        if line.contains("/bedrock/strata") {
            continue;
        }
        let parts: Vec<&str> = line.split('=').filter(|p| !p.is_empty()).collect();
        if parts.len() != 2 {
            continue;
        }
        results.push((parts[0], parts[1]));
    }
    results
}

/// Mirrors `JavaChecker::finished(int exitcode, QProcess::ExitStatus)`.
///
/// `crashed_or_exit_1` corresponds to
/// `status == QProcess::CrashExit || exitcode == 1`.
pub fn interpret(
    crashed_or_exit_1: bool,
    stdout: &str,
    stderr: &str,
) -> Result {
    let mut result = Result {
        validity: Validity::Errored,
        is_64bit: false,
        mojang_platform: "",
        real_platform: String::new(),
        java_version: String::new(),
        java_vendor: String::new(),
        out_log: stdout.to_string(),
        error_log: stderr.to_string(),
    };

    if crashed_or_exit_1 {
        return result; // Validity::Errored
    }

    let results = parse_key_values(stdout);
    let get = |key: &str| results.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);

    let (Some(os_arch), Some(java_version), Some(java_vendor)) =
        (get("os.arch"), get("java.version"), get("java.vendor"))
    else {
        result.validity = Validity::ReturnedInvalidData;
        return result;
    };

    let is_64 = matches!(
        os_arch,
        "x86_64" | "amd64" | "aarch64" | "arm64" | "riscv64" | "ppc64le" | "ppc64"
    );

    result.validity = Validity::Valid;
    result.is_64bit = is_64;
    result.mojang_platform = if is_64 { "64" } else { "32" };
    result.real_platform = os_arch.to_string();
    result.java_version = java_version.to_string();
    result.java_vendor = java_vendor.to_string();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "os.arch=amd64\njava.version=21.0.2\njava.vendor=Temurin\n";

    #[test]
    fn valid_output() {
        let r = interpret(false, GOOD, "");
        assert_eq!(r.validity, Validity::Valid);
        assert!(r.is_64bit);
        assert_eq!(r.mojang_platform, "64");
        assert_eq!(r.real_platform, "amd64");
        assert_eq!(r.java_version, "21.0.2");
        assert_eq!(r.java_vendor, "Temurin");
    }

    #[test]
    fn crash_or_exit_1_is_errored() {
        let r = interpret(true, GOOD, "");
        assert_eq!(r.validity, Validity::Errored);
    }

    #[test]
    fn missing_keys_is_invalid_data() {
        let r = interpret(false, "os.arch=amd64\n", "");
        assert_eq!(r.validity, Validity::ReturnedInvalidData);
    }

    #[test]
    fn bedrock_garbage_is_skipped() {
        let noisy = "/bedrock/strata something=weird\nos.arch=aarch64\njava.version=17\njava.vendor=zulu\n";
        let r = interpret(false, noisy, "");
        assert_eq!(r.validity, Validity::Valid);
        assert_eq!(r.real_platform, "aarch64");
        assert_eq!(r.mojang_platform, "64");
    }

    #[test]
    fn malformed_lines_are_skipped() {
        // C++ splits on '=' with SkipEmptyParts and requires exactly 2
        // parts, so "a=b=c", "=empty" and "key=" are all dropped.
        let out = "os.arch=x86\nbroken\n=empty\nkey=\njava.version=8\njava.vendor=oracle\n";
        let r = interpret(false, out, "");
        assert_eq!(r.validity, Validity::Valid);
        assert_eq!(r.real_platform, "x86");
        assert_eq!(r.mojang_platform, "32");
    }
}
