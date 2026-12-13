// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `GZip` namespace from `launcher/GZip.h/cpp`.
//! Uses `flate2` for compression/decompression.

use std::io::{Read, Write};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;

/// Decompress gzip data. Mirrors `GZip::unzip`.
pub fn unzip(compressed: &[u8]) -> crate::Result<Vec<u8>> {
    if compressed.is_empty() {
        return Ok(Vec::new());
    }

    let mut decoder = GzDecoder::new(compressed);
    let mut uncompressed = Vec::new();
    decoder.read_to_end(&mut uncompressed)?;
    Ok(uncompressed)
}

/// Compress data with gzip. Mirrors `GZip::zip`.
pub fn zip(uncompressed: &[u8]) -> crate::Result<Vec<u8>> {
    if uncompressed.is_empty() {
        return Ok(Vec::new());
    }

    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(uncompressed)?;
    encoder.finish().map_err(Into::into)
}

/// Read a gzip file in blocks, calling a handler for each block.
/// Mirrors `GZip::readGzFileByBlocks`.
pub fn read_gz_file_by_blocks<F>(path: &std::path::Path, mut handle_block: F) -> crate::Result<()>
where
    F: FnMut(&[u8]) -> bool,
{
    use std::fs::File;
    use std::io::BufReader;

    let file = File::open(path)?;
    let mut decoder = GzDecoder::new(BufReader::new(file));
    let mut buffer = [0u8; 16384];

    loop {
        let n = decoder.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        if !handle_block(&buffer[..n]) {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zip_unzip() {
        let data = b"Hello, World! This is a test string for gzip compression.";
        let compressed = zip(data).unwrap();
        let decompressed = unzip(&compressed).unwrap();
        assert_eq!(decompressed, data);
    }

    #[test]
    fn test_empty() {
        assert_eq!(unzip(&[]).unwrap(), Vec::<u8>::new());
        assert_eq!(zip(&[]).unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn test_read_gz_file() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.gz");
        let data = b"Test content for gzip file reading.";
        let compressed = zip(data).unwrap();
        std::fs::write(&path, compressed).unwrap();

        let mut blocks = Vec::new();
        read_gz_file_by_blocks(&path, |block| {
            blocks.extend_from_slice(block);
            true
        }).unwrap();
        assert_eq!(blocks, data);
    }
}