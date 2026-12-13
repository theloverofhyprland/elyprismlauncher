// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `MinecraftTarget` from `launcher/minecraft/launch/MinecraftTarget.h`.
//! Target for connecting to a Minecraft server.

use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

/// Minecraft server target. Mirrors `MinecraftTarget`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MinecraftTarget {
    pub address: String,
    pub port: u16,
    pub world: String,
}

impl MinecraftTarget {
    pub fn new(address: String, port: u16, world: String) -> Self {
        Self { address, port, world }
    }

    /// Parse address string. Mirrors `MinecraftTarget::parse`.
    pub fn parse(full_address: &str, use_world: bool) -> Self {
        let (address, port) = if let Some(idx) = full_address.rfind(':') {
            let addr = &full_address[..idx];
            let port = full_address[idx + 1..].parse().unwrap_or(25565);
            (addr.to_string(), port)
        } else {
            (full_address.to_string(), 25565)
        };
        
        let world = if use_world { "world".to_string() } else { String::new() };
        
        Self { address, port, world }
    }

    pub fn socket_addr(&self) -> Option<SocketAddr> {
        format!("{}:{}", self.address, self.port).parse().ok()
    }

    pub fn to_string(&self) -> String {
        format!("{}:{}", self.address, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_with_port() {
        let target = MinecraftTarget::parse("localhost:25565", false);
        assert_eq!(target.address, "localhost");
        assert_eq!(target.port, 25565);
    }

    #[test]
    fn test_parse_without_port() {
        let target = MinecraftTarget::parse("example.com", false);
        assert_eq!(target.address, "example.com");
        assert_eq!(target.port, 25565);
    }

    #[test]
    fn test_parse_ipv6() {
        let target = MinecraftTarget::parse("[::1]:25565", false);
        assert_eq!(target.address, "[::1]");
        assert_eq!(target.port, 25565);
    }
}