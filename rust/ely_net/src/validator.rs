// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::Validator` from `launcher/net/Validator.h`.
//! Interface for validating HTTP requests/responses.

use async_trait::async_trait;
use bytes::Bytes;
use reqwest::{Request, Response};

/// Validator trait for HTTP request/response validation.
/// Mirrors `Net::Validator` virtual methods.
#[async_trait]
pub trait Validator: Send + Sync {
    /// Initialize validator with request.
    async fn init(&self, request: &mut Request) -> bool;

    /// Validate a chunk of response data.
    async fn write(&self, data: &mut Bytes) -> bool;

    /// Abort validation.
    async fn abort(&self) -> bool;

    /// Validate complete response.
    async fn validate(&self, response: &Response) -> bool;
}

/// Checksum validator (SHA256, MD5, etc.).
/// Mirrors `ChecksumValidator` from `launcher/net/ChecksumValidator.h`.
pub struct ChecksumValidator {
    expected_hash: String,
    algorithm: ChecksumAlgorithm,
    hasher: Box<dyn ChecksumHasher>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChecksumAlgorithm {
    Sha256,
    Sha1,
    Md5,
    Xxh3,
}

pub trait ChecksumHasher: Send + Sync {
    fn update(&mut self, data: &[u8]);
    fn finalize(&mut self) -> String;
    fn reset(&mut self);
}

impl ChecksumValidator {
    pub fn new(expected_hash: String, algorithm: ChecksumAlgorithm) -> Self {
        let hasher: Box<dyn ChecksumHasher> = match algorithm {
            ChecksumAlgorithm::Sha256 => Box::new(Sha256Hasher::new()),
            ChecksumAlgorithm::Sha1 => Box::new(Sha1Hasher::new()),
            ChecksumAlgorithm::Md5 => Box::new(Md5Hasher::new()),
            ChecksumAlgorithm::Xxh3 => Box::new(Xxh3Hasher::new()),
        };
        Self {
            expected_hash,
            algorithm,
            hasher,
        }
    }
}

#[async_trait]
impl Validator for ChecksumValidator {
    async fn init(&self, _request: &mut Request) -> bool {
        true
    }

    async fn write(&self, data: &mut Bytes) -> bool {
        self.hasher.update(data);
        true
    }

    async fn abort(&self) -> bool {
        true
    }

    async fn validate(&self, _response: &Response) -> bool {
        let computed = self.hasher.finalize();
        computed.eq_ignore_ascii_case(&self.expected_hash)
    }
}

// Hasher implementations
struct Sha256Hasher {
    hasher: sha2::Sha256,
}

impl Sha256Hasher {
    fn new() -> Self {
        Self { hasher: sha2::Sha256::new() }
    }
}

impl ChecksumHasher for Sha256Hasher {
    fn update(&mut self, data: &[u8]) {
        use sha2::Digest;
        self.hasher.update(data);
    }

    fn finalize(&mut self) -> String {
        use sha2::Digest;
        let result = self.hasher.finalize_reset();
        hex::encode(result)
    }

    fn reset(&mut self) {
        self.hasher = sha2::Sha256::new();
    }
}

struct Sha1Hasher {
    hasher: sha1::Sha1,
}

impl Sha1Hasher {
    fn new() -> Self {
        Self { hasher: sha1::Sha1::new() }
    }
}

impl ChecksumHasher for Sha1Hasher {
    fn update(&mut self, data: &[u8]) {
        use sha1::Digest;
        self.hasher.update(data);
    }

    fn finalize(&mut self) -> String {
        use sha1::Digest;
        let result = self.hasher.finalize_reset();
        hex::encode(result)
    }

    fn reset(&mut self) {
        self.hasher = sha1::Sha1::new();
    }
}

struct Md5Hasher {
    hasher: md5::Md5,
}

impl Md5Hasher {
    fn new() -> Self {
        Self { hasher: md5::Md5::new() }
    }
}

impl ChecksumHasher for Md5Hasher {
    fn update(&mut self, data: &[u8]) {
        use md5::Digest;
        self.hasher.update(data);
    }

    fn finalize(&mut self) -> String {
        use md5::Digest;
        let result = self.hasher.finalize_reset();
        hex::encode(result)
    }

    fn reset(&mut self) {
        self.hasher = md5::Md5::new();
    }
}

struct Xxh3Hasher {
    hasher: xxhash_rust::xxh3::Xxh3,
}

impl Xxh3Hasher {
    fn new() -> Self {
        Self { hasher: xxhash_rust::xxh3::Xxh3::new() }
    }
}

impl ChecksumHasher for Xxh3Hasher {
    fn update(&mut self, data: &[u8]) {
        self.hasher.update(data);
    }

    fn finalize(&mut self) -> String {
        let result = self.hasher.digest();
        format!("{:x}", result)
    }

    fn reset(&mut self) {
        self.hasher = xxhash_rust::xxh3::Xxh3::new();
    }
}