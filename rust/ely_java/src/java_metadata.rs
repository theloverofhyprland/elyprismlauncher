// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JavaMetadata` from `launcher/java/JavaMetadata.h`.
//! Java installation metadata and vendor detection.

use crate::java_version::JavaVersion;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Java vendor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum JavaVendor {
    Unknown = 0,
    Oracle = 1,
    OpenJDK = 2,
    Adoptium = 3,
    Temurin = 4,
    Corretto = 5,
    Zulu = 6,
    Liberica = 7,
    SapMachine = 8,
    Microsoft = 9,
    GraalVM = 10,
    Dragonwell = 11,
    JetBrains = 12,
}

/// Java distribution info.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JavaDistribution {
    pub vendor: JavaVendor,
    pub name: String,
    pub version: JavaVersion,
    pub build_info: String,
    pub url: String,
}

/// Java runtime metadata. Mirrors `JavaMetadata`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JavaMetadata {
    pub distribution: Option<JavaDistribution>,
    pub runtime_name: String,
    pub runtime_version: String,
    pub vm_name: String,
    pub vm_version: String,
    pub vm_vendor: String,
    pub vm_info: String,
    pub class_path: String,
    pub library_path: String,
    pub boot_class_path: String,
    pub system_properties: HashMap<String, String>,
    pub uptime: u64,
    pub start_time: u64,
    pub input_arguments: Vec<String>,
}

impl JavaMetadata {
    /// Detect vendor from version string and system properties.
    pub fn detect_vendor(version_output: &str, sys_props: &HashMap<String, String>) -> JavaVendor {
        let output_lower = version_output.to_lowercase();
        
        if output_lower.contains("oracle") {
            JavaVendor::Oracle
        } else if output_lower.contains("adoptium") || output_lower.contains("temurin") {
            JavaVendor::Temurin
        } else if output_lower.contains("corretto") {
            JavaVendor::Corretto
        } else if output_lower.contains("zulu") {
            JavaVendor::Zulu
        } else if output_lower.contains("liberica") {
            JavaVendor::Liberica
        } else if output_lower.contains("sapmachine") {
            JavaVendor::SapMachine
        } else if output_lower.contains("microsoft") {
            JavaVendor::Microsoft
        } else if output_lower.contains("graal") {
            JavaVendor::GraalVM
        } else if output_lower.contains("dragonwell") {
            JavaVendor::Dragonwell
        } else if output_lower.contains("jetbrains") {
            JavaVendor::JetBrains
        } else if output_lower.contains("openjdk") {
            JavaVendor::OpenJDK
        } else {
            JavaVendor::Unknown
        }
    }

    /// Parse Java system properties into metadata.
    pub fn from_system_properties(props: HashMap<String, String>) -> Self {
        let mut metadata = Self::default();
        
        metadata.runtime_name = props.get("java.runtime.name").cloned().unwrap_or_default();
        metadata.runtime_version = props.get("java.runtime.version").cloned().unwrap_or_default();
        metadata.vm_name = props.get("java.vm.name").cloned().unwrap_or_default();
        metadata.vm_version = props.get("java.vm.version").cloned().unwrap_or_default();
        metadata.vm_vendor = props.get("java.vm.vendor").cloned().unwrap_or_default();
        metadata.vm_info = props.get("java.vm.info").cloned().unwrap_or_default();
        metadata.class_path = props.get("java.class.path").cloned().unwrap_or_default();
        metadata.library_path = props.get("java.library.path").cloned().unwrap_or_default();
        metadata.boot_class_path = props.get("sun.boot.class.path").cloned().unwrap_or_default();
        metadata.system_properties = props;
        
        // Detect distribution
        metadata.distribution = Some(JavaDistribution {
            vendor: Self::detect_vendor(&metadata.vm_name, &props),
            name: metadata.vm_name.clone(),
            version: crate::java_version::JavaVersion::new(metadata.runtime_version.clone()),
            build_info: metadata.vm_info.clone(),
            url: Self::vendor_url(Self::detect_vendor(&metadata.vm_name, &props)),
        });
        
        metadata
    }

    fn vendor_url(vendor: JavaVendor) -> String {
        match vendor {
            JavaVendor::Oracle => "https://www.oracle.com/java/",
            JavaVendor::OpenJDK => "https://openjdk.org/",
            JavaVendor::Adoptium => "https://adoptium.net/",
            JavaVendor::Temurin => "https://adoptium.net/temurin/",
            JavaVendor::Corretto => "https://aws.amazon.com/corretto/",
            JavaVendor::Zulu => "https://www.azul.com/downloads/zulu/",
            JavaVendor::Liberica => "https://bell-sw.com/liberica/",
            JavaVendor::SapMachine => "https://sap.github.io/SapMachine/",
            JavaVendor::Microsoft => "https://www.microsoft.com/openjdk",
            JavaVendor::GraalVM => "https://www.graalvm.org/",
            JavaVendor::Dragonwell => "https://github.com/dragonwell-project/dragonwell8",
            JavaVendor::JetBrains => "https://www.jetbrains.com/jbr/",
            JavaVendor::Unknown => "",
        }.to_string()
    }
}

impl JavaVendor {
    pub fn display_name(&self) -> &'static str {
        match self {
            JavaVendor::Unknown => "Unknown",
            JavaVendor::Oracle => "Oracle",
            JavaVendor::OpenJDK => "OpenJDK",
            JavaVendor::Adoptium => "Adoptium",
            JavaVendor::Temurin => "Eclipse Temurin",
            JavaVendor::Corretto => "Amazon Corretto",
            JavaVendor::Zulu => "Azul Zulu",
            JavaVendor::Liberica => "BellSoft Liberica",
            JavaVendor::SapMachine => "SapMachine",
            JavaVendor::Microsoft => "Microsoft Build of OpenJDK",
            JavaVendor::GraalVM => "GraalVM",
            JavaVendor::Dragonwell => "Alibaba Dragonwell",
            JavaVendor::JetBrains => "JetBrains Runtime",
        }
    }
}