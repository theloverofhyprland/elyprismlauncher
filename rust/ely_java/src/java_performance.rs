// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JavaPerformance` from `launcher/java/JavaPerformance.h`.
//! Java performance tuning and JVM argument optimization.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// JVM argument preset.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JvmPreset {
    pub name: String,
    pub args: Vec<String>,
    pub description: String,
}

/// Garbage collector configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GcConfig {
    pub gc_type: GcType,
    pub heap_size: String,      // e.g., "2G"
    pub max_gc_pause: Option<String>,
    pub parallel_threads: Option<u32>,
    pub additional_args: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum GcType {
    G1GC = 0,
    ZGC = 1,
    Shenandoah = 2,
    Parallel = 3,
    Serial = 4,
}

/// Memory configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryConfig {
    pub min_heap: String,
    pub max_heap: String,
    pub metaspace: Option<String>,
    pub compressed_oops: bool,
}

/// Java performance tuning. Mirrors `JavaPerformance`.
pub struct JavaPerformance;

impl JavaPerformance {
    /// Get recommended GC config for given heap size.
    pub fn recommend_gc(heap_size_gb: u32) -> GcConfig {
        if heap_size_gb >= 8 {
            GcConfig {
                gc_type: GcType::ZGC,
                heap_size: format!("{}G", heap_size_gb),
                max_gc_pause: Some("10ms".to_string()),
                parallel_threads: None,
                additional_args: vec![
                    "-XX:+UnlockExperimentalVMOptions".to_string(),
                    "-XX:+UseZGC".to_string(),
                ],
            }
        } else if heap_size_gb >= 4 {
            GcConfig {
                gc_type: GcType::G1GC,
                heap_size: format!("{}G", heap_size_gb),
                max_gc_pause: Some("200ms".to_string()),
                parallel_threads: Some(4),
                additional_args: vec![
                    "-XX:+UseG1GC".to_string(),
                    "-XX:+ParallelRefProcEnabled".to_string(),
                    "-XX:MaxGCPauseMillis=200".to_string(),
                ],
            }
        } else {
            GcConfig {
                gc_type: GcType::G1GC,
                heap_size: format!("{}G", heap_size_gb),
                max_gc_pause: Some("100ms".to_string()),
                parallel_threads: Some(2),
                additional_args: vec![
                    "-XX:+UseG1GC".to_string(),
                    "-XX:MaxGCPauseMillis=100".to_string(),
                ],
            }
        }
    }

    /// Get recommended memory config.
    pub fn recommend_memory(total_ram_gb: u32, allocated_gb: u32) -> MemoryConfig {
        let max_heap = allocated_gb.min(total_ram_gb - 1).max(1);
        let min_heap = (max_heap / 2).max(1);
        
        MemoryConfig {
            min_heap: format!("{}G", min_heap),
            max_heap: format!("{}G", max_heap),
            metaspace: Some("256M".to_string()),
            compressed_oops: true,
        }
    }

    /// Build JVM arguments from configs.
    pub fn build_jvm_args(gc: &GcConfig, memory: &MemoryConfig) -> Vec<String> {
        let mut args = Vec::new();
        
        // Memory
        args.push(format!("-Xms{}", memory.min_heap));
        args.push(format!("-Xmx{}", memory.max_heap));
        
        if let Some(metaspace) = &memory.metaspace {
            args.push(format!("-XX:MetaspaceSize={}", metaspace));
            args.push(format!("-XX:MaxMetaspaceSize={}", metaspace));
        }
        
        if memory.compressed_oops {
            args.push("-XX:+UseCompressedOops".to_string());
        }
        
        // GC
        match gc.gc_type {
            GcType::G1GC => {
                args.push("-XX:+UseG1GC".to_string());
            }
            GcType::ZGC => {
                args.push("-XX:+UnlockExperimentalVMOptions".to_string());
                args.push("-XX:+UseZGC".to_string());
            }
            GcType::Shenandoah => {
                args.push("-XX:+UnlockExperimentalVMOptions".to_string());
                args.push("-XX:+UseShenandoahGC".to_string());
            }
            GcType::Parallel => {
                args.push("-XX:+UseParallelGC".to_string());
            }
            GcType::Serial => {
                args.push("-XX:+UseSerialGC".to_string());
            }
        }
        
        if let Some(pause) = &gc.max_gc_pause {
            args.push(format!("-XX:MaxGCPauseMillis={}", pause.trim_end_matches("ms")));
        }
        
        if let Some(threads) = gc.parallel_threads {
            args.push(format!("-XX:ParallelGCThreads={}", threads));
            args.push(format!("-XX:ConcGCThreads={}", threads));
        }
        
        args.extend(gc.additional_args.clone());
        
        // Common optimizations
        args.push("-XX:+UseStringDeduplication".to_string());
        args.push("-XX:+OptimizeStringConcat".to_string());
        
        args
    }

    /// Get predefined JVM presets.
    pub fn get_presets() -> HashMap<String, JvmPreset> {
        let mut presets = HashMap::new();
        
        presets.insert("vanilla".to_string(), JvmPreset {
            name: "Vanilla".to_string(),
            args: vec![
                "-Xmx2G".to_string(),
            ],
            description: "Default vanilla Minecraft settings".to_string(),
        });
        
        presets.insert("performance".to_string(), JvmPreset {
            name: "Performance".to_string(),
            args: Self::build_jvm_args(
                &GcConfig {
                    gc_type: GcType::G1GC,
                    heap_size: "4G".to_string(),
                    max_gc_pause: Some("200ms".to_string()),
                    parallel_threads: Some(4),
                    additional_args: vec![],
                },
                &MemoryConfig {
                    min_heap: "2G".to_string(),
                    max_heap: "4G".to_string(),
                    metaspace: Some("256M".to_string()),
                    compressed_oops: true,
                },
            ),
            description: "Optimized for performance on 8GB+ RAM".to_string(),
        });
        
        presets.insert("low_memory".to_string(), JvmPreset {
            name: "Low Memory".to_string(),
            args: Self::build_jvm_args(
                &GcConfig {
                    gc_type: GcType::G1GC,
                    heap_size: "2G".to_string(),
                    max_gc_pause: Some("100ms".to_string()),
                    parallel_threads: Some(2),
                    additional_args: vec![],
                },
                &MemoryConfig {
                    min_heap: "1G".to_string(),
                    max_heap: "2G".to_string(),
                    metaspace: Some("128M".to_string()),
                    compressed_oops: true,
                },
            ),
            description: "Optimized for systems with 4GB RAM".to_string(),
        });
        
        presets
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gc_recommendation() {
        let gc = JavaPerformance::recommend_gc(4);
        assert_eq!(gc.gc_type, GcType::G1GC);
        
        let gc = JavaPerformance::recommend_gc(16);
        assert_eq!(gc.gc_type, GcType::ZGC);
    }

    #[test]
    fn test_memory_recommendation() {
        let mem = JavaPerformance::recommend_memory(16, 8);
        assert_eq!(mem.max_heap, "8G");
        assert_eq!(mem.min_heap, "4G");
    }
}