//! CRC32 and SHA-1 of a ROM or disc image, in one pass, the way No-Intro and
//! Redump list them. Large images take seconds: call from `spawn_blocking`.

use std::io::Read;
use std::path::Path;

use sha1::{Digest, Sha1};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileHashes {
    pub size: u64,
    /// Lowercase hex.
    pub crc32: String,
    /// Lowercase hex.
    pub sha1: String,
}

/// iNES and NES 2.0 files start with this 16-byte header, which No-Intro's
/// headerless DATs leave out.
const INES_MAGIC: &[u8; 4] = b"NES\x1a";
const INES_HEADER_BYTES: usize = 16;

pub fn hash_file(path: &Path) -> std::io::Result<FileHashes> {
    let mut file = std::fs::File::open(path)?;
    hash_reader(&mut file, 0)
}

/// Hashes the ROM data only, without an iNES header when there is one.
/// Returns `None` for files without a header.
pub fn hash_without_nes_header(path: &Path) -> std::io::Result<Option<FileHashes>> {
    let mut file = std::fs::File::open(path)?;
    let mut magic = [0_u8; 4];
    if file.read_exact(&mut magic).is_err() || &magic != INES_MAGIC {
        return Ok(None);
    }
    let mut file = std::fs::File::open(path)?;
    hash_reader(&mut file, INES_HEADER_BYTES).map(Some)
}

fn hash_reader(reader: &mut dyn Read, skip: usize) -> std::io::Result<FileHashes> {
    let mut crc = crc32fast::Hasher::new();
    let mut sha1 = Sha1::new();
    let mut size = 0_u64;
    let mut to_skip = skip;
    let mut buffer = vec![0_u8; 1024 * 1024];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let skipped = to_skip.min(read);
        to_skip -= skipped;
        let data = &buffer[skipped..read];
        crc.update(data);
        sha1.update(data);
        size += data.len() as u64;
    }
    Ok(FileHashes {
        size,
        crc32: format!("{:08x}", crc.finalize()),
        sha1: sha1
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_known_hashes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.bin");
        std::fs::write(&path, b"The quick brown fox jumps over the lazy dog").unwrap();
        let hashes = hash_file(&path).unwrap();
        assert_eq!(hashes.size, 43);
        assert_eq!(hashes.crc32, "414fa339");
        assert_eq!(hashes.sha1, "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12");
    }

    #[test]
    fn hashes_nes_roms_without_their_header() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.nes");
        let mut bytes = b"NES\x1a".to_vec();
        bytes.resize(16, 0);
        bytes.extend_from_slice(b"The quick brown fox jumps over the lazy dog");
        std::fs::write(&path, bytes).unwrap();
        let headerless = hash_without_nes_header(&path).unwrap().unwrap();
        assert_eq!(headerless.sha1, "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12");

        let plain = dir.path().join("b.bin");
        std::fs::write(&plain, b"no header").unwrap();
        assert_eq!(hash_without_nes_header(&plain).unwrap(), None);
    }
}
