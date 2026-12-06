//! The zlib of a compressed structure (`compression` 1), over `flate2`.

use std::io::{self, Read, Write};

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;

#[derive(Debug)]
pub(crate) enum InflateError {
    Corrupt,
    TooLarge,
}

/// The level the game compresses at.
const LEVEL: u32 = 7;

/// Bytes after the end of the stream are not read, as in the game.
pub(crate) fn inflate(data: &[u8], limit: usize) -> Result<Vec<u8>, InflateError> {
    let mut out = Vec::with_capacity(data.len().saturating_mul(6).min(limit));
    // One byte past the limit tells a stream that ends at it from one that goes on.
    let mut decoder =
        ZlibDecoder::new(data).take(u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1));
    decoder
        .read_to_end(&mut out)
        .map_err(|_| InflateError::Corrupt)?;
    if out.len() > limit {
        return Err(InflateError::TooLarge);
    }
    Ok(out)
}

pub(crate) fn deflate(data: &[u8]) -> io::Result<Vec<u8>> {
    let mut encoder = ZlibEncoder::new(Vec::with_capacity(data.len() / 4), Compression::new(LEVEL));
    encoder.write_all(data)?;
    encoder.finish()
}

pub(crate) fn inflates_to(data: &[u8], expected: &[u8]) -> bool {
    inflate(data, expected.len()).is_ok_and(|inflated| inflated == expected)
}
