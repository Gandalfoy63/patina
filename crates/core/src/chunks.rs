//! Content-defined chunks for delta updates. The Depot and the launcher cut
//! files with the same FastCDC parameters, so a chunk the launcher already
//! has keeps its hash even when data before it moved. Every chunk and the
//! whole file are checked by BLAKE3, so chunking can only cost reuse, never
//! a wrong file.

use std::io::Read;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const MIN_CHUNK_BYTES: usize = 256 * 1024;
pub const AVERAGE_CHUNK_BYTES: usize = 1024 * 1024;
pub const MAX_CHUNK_BYTES: usize = 4 * 1024 * 1024;
/// Smaller files always download whole: a patch would save too little.
pub const MIN_DELTA_FILE_BYTES: u64 = 8 * 1024 * 1024;
/// Stored form of one chunk: its length (u32, little endian) and BLAKE3.
pub const PACKED_CHUNK_BYTES: usize = 4 + 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chunk {
    pub length: u32,
    pub hash: [u8; 32],
}

/// A whole file's BLAKE3 and its chunks, from one read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkedFile {
    pub blake3: String,
    pub size: u64,
    pub chunks: Vec<Chunk>,
}

/// `GET /api/v1/games/{id}/chunks`: one file's chunks, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileChunks {
    /// The whole file's BLAKE3 these chunks were cut from.
    pub blake3: String,
    pub chunks: Vec<FileChunk>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileChunk {
    pub length: u32,
    pub blake3: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 {
        return None;
    }
    let mut hash = [0_u8; 32];
    for (index, byte) in hash.iter_mut().enumerate() {
        *byte = u8::from_str_radix(text.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some(hash)
}

/// Reads `reader` to the end: BLAKE3 of everything, and each chunk's BLAKE3.
pub fn chunk_reader(reader: impl Read) -> std::io::Result<ChunkedFile> {
    let mut whole = blake3::Hasher::new();
    let mut chunks = Vec::new();
    let mut size = 0_u64;
    let cutter = fastcdc::v2020::StreamCDC::new(
        reader,
        MIN_CHUNK_BYTES,
        AVERAGE_CHUNK_BYTES,
        MAX_CHUNK_BYTES,
    );
    for chunk in cutter {
        let chunk = chunk.map_err(std::io::Error::from)?;
        whole.update(&chunk.data);
        size += chunk.data.len() as u64;
        chunks.push(Chunk {
            // At most MAX_CHUNK_BYTES, which fits.
            length: u32::try_from(chunk.length).unwrap_or(u32::MAX),
            hash: *blake3::hash(&chunk.data).as_bytes(),
        });
    }
    Ok(ChunkedFile {
        blake3: whole.finalize().to_hex().to_string(),
        size,
        chunks,
    })
}

pub fn pack(chunks: &[Chunk]) -> Vec<u8> {
    let mut packed = Vec::with_capacity(chunks.len() * PACKED_CHUNK_BYTES);
    for chunk in chunks {
        packed.extend_from_slice(&chunk.length.to_le_bytes());
        packed.extend_from_slice(&chunk.hash);
    }
    packed
}

pub fn unpack(packed: &[u8]) -> Option<Vec<Chunk>> {
    if !packed.len().is_multiple_of(PACKED_CHUNK_BYTES) {
        return None;
    }
    packed
        .as_chunks::<PACKED_CHUNK_BYTES>()
        .0
        .iter()
        .map(|bytes| {
            let length = u32::from_le_bytes(bytes[..4].try_into().ok()?);
            let hash: [u8; 32] = bytes[4..].try_into().ok()?;
            Some(Chunk { length, hash })
        })
        .collect()
}

impl From<&Chunk> for FileChunk {
    fn from(chunk: &Chunk) -> Self {
        Self {
            length: chunk.length,
            blake3: hex(&chunk.hash),
        }
    }
}

impl FileChunk {
    /// `None` for a chunk with a bad hash or an impossible length.
    pub fn to_chunk(&self) -> Option<Chunk> {
        let length = usize::try_from(self.length).ok()?;
        if length == 0 || length > MAX_CHUNK_BYTES {
            return None;
        }
        Some(Chunk {
            length: self.length,
            hash: from_hex(&self.blake3)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bytes that look random enough for cut points to appear.
    fn noise(length: usize, seed: u64) -> Vec<u8> {
        let mut state = seed;
        (0..length)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state.to_le_bytes()[0]
            })
            .collect()
    }

    #[test]
    fn chunks_cover_the_file_and_hash_it_whole() {
        let data = noise(6 * 1024 * 1024, 7);
        let chunked = chunk_reader(data.as_slice()).unwrap();
        assert_eq!(chunked.blake3, blake3::hash(&data).to_hex().to_string());
        assert_eq!(chunked.size, data.len() as u64);
        let total: u64 = chunked
            .chunks
            .iter()
            .map(|chunk| u64::from(chunk.length))
            .sum();
        assert_eq!(total, data.len() as u64);
        assert!(chunked.chunks.len() > 1);
        assert_eq!(unpack(&pack(&chunked.chunks)).unwrap(), chunked.chunks);
    }

    #[test]
    fn inserted_data_keeps_most_chunks() {
        let original = noise(8 * 1024 * 1024, 11);
        let mut changed = noise(300 * 1024, 5);
        changed.extend_from_slice(&original);
        let before = chunk_reader(original.as_slice()).unwrap().chunks;
        let after = chunk_reader(changed.as_slice()).unwrap().chunks;
        let kept = after.iter().filter(|chunk| before.contains(chunk)).count();
        assert!(kept + 2 >= before.len(), "kept {kept} of {}", before.len());
    }

    #[test]
    fn wire_chunks_round_trip_and_bad_ones_are_refused() {
        let chunk = Chunk {
            length: 1024,
            hash: [0xab; 32],
        };
        assert_eq!(FileChunk::from(&chunk).to_chunk(), Some(chunk));
        let bad = FileChunk {
            length: 0,
            blake3: "ab".repeat(32),
        };
        assert_eq!(bad.to_chunk(), None);
        assert!(unpack(&[0; 5]).is_none());
    }
}
