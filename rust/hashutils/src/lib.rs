// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/helpers/HashUtils.cpp`.
//!
//! `Hasher` (the QtConcurrent task) stays in C++; what's ported is the
//! algorithm selection, `algorithmToString`/`algorithmFromString`, and the
//! `hash()` computation over in-memory data (reading the file is the
//! caller's I/O job — the C++ opens a QFile and hashes its contents).
//!
//! The Murmur2 branch is the CurseForge-specific one: bytes 9 (tab),
//! 10 (LF), 13 (CR) and 32 (space) are filtered out before hashing, and
//! the hash is computed over the filtered byte count as the length, with
//! seed 1.

use ely_modindex::ResourceProvider;
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

/// Mirrors `enum class Algorithm` (HashUtils.h).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Md4,
    Md5,
    Sha1,
    Sha256,
    Sha512,
    Murmur2,
    Unknown,
}

/// Mirrors `QString Hashing::algorithmToString(Algorithm)`.
pub fn algorithm_to_string(t: Algorithm) -> &'static str {
    match t {
        Algorithm::Md4 => "md4",
        Algorithm::Md5 => "md5",
        Algorithm::Sha1 => "sha1",
        Algorithm::Sha256 => "sha256",
        Algorithm::Sha512 => "sha512",
        Algorithm::Murmur2 => "murmur2",
        Algorithm::Unknown => "unknown",
    }
}

/// Mirrors `Algorithm Hashing::algorithmFromString(QString)` — unknown
/// strings map to Unknown (which hash() turns into "").
pub fn algorithm_from_string(t: &str) -> Algorithm {
    match t {
        "md4" => Algorithm::Md4,
        "md5" => Algorithm::Md5,
        "sha1" => Algorithm::Sha1,
        "sha256" => Algorithm::Sha256,
        "sha512" => Algorithm::Sha512,
        "murmur2" => Algorithm::Murmur2,
        _ => Algorithm::Unknown,
    }
}

/// Mirrors `Hasher::Ptr createHasher(file_path, provider)` — the algorithm
/// choice per provider (the task wrapper stays in C++).
pub fn algorithm_for_provider(provider: ResourceProvider) -> Option<Algorithm> {
    match provider {
        ResourceProvider::Modrinth => {
            // ProviderCapabilities::hashType(MODRINTH).first()
            Some(Algorithm::Sha512)
        }
        ResourceProvider::Flame => Some(Algorithm::Murmur2),
        _ => {
            // qCritical: "Unrecognized mod platform!"
            None
        }
    }
}

/// Mirrors `QString Hashing::hash(QIODevice*, Algorithm)` over data.
pub fn hash(data: &[u8], t: Algorithm) -> String {
    match t {
        Algorithm::Murmur2 => {
            // CF-specific: filter out tabs, LFs, CRs and spaces first
            let filtered: Vec<u8> =
                data.iter().copied().filter(|&c| !(c == 9 || c == 10 || c == 13 || c == 32)).collect();
            murmurhash2_x86_32(&filtered, 1).to_string()
        }
        Algorithm::Md4 => hex::encode(md4_digest(data)),
        Algorithm::Md5 => hex::encode(Md5::digest(data)),
        Algorithm::Sha1 => hex::encode(Sha1::digest(data)),
        Algorithm::Sha256 => hex::encode(Sha256::digest(data)),
        Algorithm::Sha512 => hex::encode(Sha512::digest(data)),
        // Unknown: close and return ""
        Algorithm::Unknown => String::new(),
    }
}

/// Standard MurmurHash2 x86 32-bit (the algorithm behind the CF
/// "murmur2" hashes), with the filtered length as the seed mix input.
pub fn murmurhash2_x86_32(data: &[u8], seed: u32) -> u32 {
    const M: u32 = 0x5bd1_e995;
    const R: u32 = 24;
    let len = data.len();
    let mut h = seed ^ (len as u32);
    let n = len / 4;
    for i in 0..n {
        let mut k = u32::from_le_bytes([data[i * 4], data[i * 4 + 1], data[i * 4 + 2], data[i * 4 + 3]]);
        k = k.wrapping_mul(M);
        k ^= k >> R;
        k = k.wrapping_mul(M);
        h = h.wrapping_mul(M);
        h ^= k;
    }
    let tail = &data[n * 4..];
    // mirrors the C switch on len & 3 (fall-through chain)
    if tail.len() >= 3 {
        h ^= (tail[2] as u32) << 16;
    }
    if tail.len() >= 2 {
        h ^= (tail[1] as u32) << 8;
    }
    if !tail.is_empty() {
        h ^= tail[0] as u32;
        h = h.wrapping_mul(M);
    }
    h ^= h >> 13;
    h = h.wrapping_mul(M);
    h ^= h >> 15;
    h
}

/// RFC 1320 MD4 (there is no maintained `md-4` crate, so a small
/// self-contained implementation is used).
pub fn md4_digest(data: &[u8]) -> [u8; 16] {
    let mut h: [u32; 4] = [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    // pad: message + 0x80 + zeros + 64-bit little-endian bit length
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    const K2: [usize; 16] = [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15];
    const K3: [usize; 16] = [0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15];

    for block in msg.chunks_exact(64) {
        let mut x = [0u32; 16];
        for (i, word) in x.iter_mut().enumerate() {
            *word = u32::from_le_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
        }
        let (mut a, mut b, mut c, mut d) = (h[0], h[1], h[2], h[3]);
        // round 1: F(b,c,d) = (b&c)|(!b&d)
        for i in 0..16 {
            let s = [3u32, 7, 11, 19][i % 4];
            let f = (b & c) | (!b & d);
            let new_a = a.wrapping_add(f).wrapping_add(x[i]).rotate_left(s);
            (a, b, c, d) = (d, new_a, b, c);
        }
        // round 2: G(b,c,d) = (b&c)|(b&d)|(c&d), constant 0x5a827999
        for i in 0..16 {
            let s = [3u32, 5, 9, 13][i % 4];
            let g = (b & c) | (b & d) | (c & d);
            let new_a = a.wrapping_add(g).wrapping_add(0x5a82_7999).wrapping_add(x[K2[i]]).rotate_left(s);
            (a, b, c, d) = (d, new_a, b, c);
        }
        // round 3: H(b,c,d) = b^c^d, constant 0x6ed9eba1
        for i in 0..16 {
            let s = [3u32, 9, 11, 15][i % 4];
            let hh = b ^ c ^ d;
            let new_a = a.wrapping_add(hh).wrapping_add(0x6ed9_eba1).wrapping_add(x[K3[i]]).rotate_left(s);
            (a, b, c, d) = (d, new_a, b, c);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
    }
    let mut out = [0u8; 16];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn algorithm_name_roundtrip() {
        for a in [
            Algorithm::Md4,
            Algorithm::Md5,
            Algorithm::Sha1,
            Algorithm::Sha256,
            Algorithm::Sha512,
            Algorithm::Murmur2,
        ] {
            assert_eq!(algorithm_from_string(algorithm_to_string(a)), a);
        }
        assert_eq!(algorithm_to_string(Algorithm::Unknown), "unknown");
        assert_eq!(algorithm_from_string("blake2b"), Algorithm::Unknown);
    }

    #[test]
    fn provider_algorithms() {
        assert_eq!(algorithm_for_provider(ResourceProvider::Modrinth), Some(Algorithm::Sha512));
        assert_eq!(algorithm_for_provider(ResourceProvider::Flame), Some(Algorithm::Murmur2));
    }

    #[test]
    fn known_sha1_vector() {
        // sha1("abc") = a9993e364706816aba3e25717850c26c9cd0d89d
        assert_eq!(hash(b"abc", Algorithm::Sha1), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }

    #[test]
    // NOTE: the RFC 1320 printed vectors for "abc"/"message digest" contain
    // typos; OpenSSL's legacy MD4 agrees with the values used here.
    fn known_md4_vectors_rfc1320() {
        let empty: [u8; 16] = hex::decode("31d6cfe0d16ae931b73c59d7e0c089c0").unwrap().try_into().unwrap();
        assert_eq!(md4_digest(b""), empty);
        assert_eq!(hex::encode(md4_digest(b"abc")), "a448017aaf21d8525fc10ae87aa6729d");
        assert_eq!(hex::encode(md4_digest(b"message digest")), "d9130a8164549fe818874806e1c7014b");
        // > 55 bytes exercises two blocks
        let long = vec![b'a'; 64];
        assert_eq!(hex::encode(md4_digest(&long)).len(), 32);
    }

    #[test]
    fn murmur2_filters_whitespace() {
        // empty (after filtering) input, seed 1: h = 1 ^ 0 = 1, then the
        // finalizers give 0x5bd15e36
        assert_eq!(murmurhash2_x86_32(b"", 1), 0x5bd1_5e36);
        // filtering: these must all hash the same
        let a = hash(b"abc", Algorithm::Murmur2);
        assert_eq!(a, hash(b"a\x09bc\n", Algorithm::Murmur2));
        assert_eq!(a, hash(b"a bc\r", Algorithm::Murmur2));
        // and equal the hash of the manually filtered bytes
        assert_eq!(a, murmurhash2_x86_32(b"abc", 1).to_string());
    }

    #[test]
    fn unknown_algorithm_is_empty() {
        assert_eq!(hash(b"data", Algorithm::Unknown), "");
    }
}
