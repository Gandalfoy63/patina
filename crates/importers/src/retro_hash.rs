//! RetroAchievements identifies a game by its own hash of the ROM, per
//! console (docs.retroachievements.org, "Game identification"). Cartridge
//! consoles are covered here; disc consoles hash their boot executable and
//! are not covered yet. Reads the whole file: call from `spawn_blocking`.

use std::io::Read;
use std::path::Path;

use md5::{Digest, Md5};
use patina_core::platform::Platform;

/// Larger than any cartridge these consoles had.
const MAX_ROM_BYTES: u64 = 128 * 1024 * 1024;
const INES_MAGIC: &[u8; 4] = b"NES\x1a";
const INES_HEADER_BYTES: usize = 16;
const SNES_COPIER_HEADER_BYTES: usize = 512;
const SNES_BLOCK_BYTES: usize = 8 * 1024;
/// The first word of a Nintendo 64 ROM in its three byte orders.
const N64_BIG_ENDIAN: [u8; 4] = [0x80, 0x37, 0x12, 0x40];
const N64_BYTE_SWAPPED: [u8; 4] = [0x37, 0x80, 0x40, 0x12];
const N64_LITTLE_ENDIAN: [u8; 4] = [0x40, 0x12, 0x37, 0x80];

/// The RetroAchievements console id of a platform this module can hash.
pub fn console_id(platform: Platform) -> Option<u32> {
    // From RetroAchievements' console list; id 1 (Mega Drive) is the one
    // its API docs show.
    match platform {
        Platform::N64 => Some(2),
        Platform::Snes => Some(3),
        Platform::Gb => Some(4),
        Platform::Gba => Some(5),
        Platform::Gbc => Some(6),
        Platform::Nes => Some(7),
        _ => None,
    }
}

/// The RetroAchievements hash of a ROM file, lowercase hex, or `None` for
/// a platform this module cannot hash or a file too large to be a ROM.
pub fn hash_rom(platform: Platform, path: &Path) -> std::io::Result<Option<String>> {
    if console_id(platform).is_none() {
        return Ok(None);
    }
    let file = std::fs::File::open(path)?;
    if file.metadata()?.len() > MAX_ROM_BYTES {
        return Ok(None);
    }
    let mut data = Vec::new();
    file.take(MAX_ROM_BYTES).read_to_end(&mut data)?;
    Ok(hash_bytes(platform, data))
}

fn hash_bytes(platform: Platform, mut data: Vec<u8>) -> Option<String> {
    let content: &[u8] = match platform {
        // "If the ROM starts with NES\1a, the first 16 bytes are ignored."
        Platform::Nes if data.starts_with(INES_MAGIC) => data.get(INES_HEADER_BYTES..)?,
        // "If the size of the file is 512 bytes more than a multiple of 8KB,
        // the first 512 bytes are ignored."
        Platform::Snes if data.len() % SNES_BLOCK_BYTES == SNES_COPIER_HEADER_BYTES => {
            &data[SNES_COPIER_HEADER_BYTES..]
        }
        // Byte-swapped and little-endian dumps hash as their big-endian form.
        Platform::N64 => {
            to_big_endian_n64(&mut data)?;
            &data
        }
        _ => &data,
    };
    Some(hex(&Md5::digest(content)))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn to_big_endian_n64(data: &mut [u8]) -> Option<()> {
    let first: [u8; 4] = data.get(..4)?.try_into().ok()?;
    match first {
        N64_BIG_ENDIAN => {}
        N64_BYTE_SWAPPED => data
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .for_each(|pair| pair.swap(0, 1)),
        N64_LITTLE_ENDIAN => data
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .for_each(|word| word.reverse()),
        _ => return None,
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn md5(data: &[u8]) -> String {
        hex(&Md5::digest(data))
    }

    #[test]
    fn nes_skips_only_an_ines_header() {
        let mut headed = b"NES\x1a".to_vec();
        headed.extend([0_u8; 12]);
        headed.extend(b"program");
        assert_eq!(hash_bytes(Platform::Nes, headed).unwrap(), md5(b"program"));
        assert_eq!(
            hash_bytes(Platform::Nes, b"program".to_vec()).unwrap(),
            md5(b"program")
        );
    }

    #[test]
    fn snes_skips_a_copier_header() {
        let rom = vec![7_u8; SNES_BLOCK_BYTES * 2];
        let mut headed = vec![0_u8; SNES_COPIER_HEADER_BYTES];
        headed.extend(&rom);
        assert_eq!(hash_bytes(Platform::Snes, headed).unwrap(), md5(&rom));
        assert_eq!(hash_bytes(Platform::Snes, rom.clone()).unwrap(), md5(&rom));
    }

    #[test]
    fn n64_hashes_every_byte_order_as_big_endian() {
        let big = [0x80, 0x37, 0x12, 0x40, 1, 2, 3, 4];
        let swapped = [0x37, 0x80, 0x40, 0x12, 2, 1, 4, 3];
        let little = [0x40, 0x12, 0x37, 0x80, 4, 3, 2, 1];
        let expected = md5(&big);
        assert_eq!(hash_bytes(Platform::N64, big.to_vec()).unwrap(), expected);
        assert_eq!(
            hash_bytes(Platform::N64, swapped.to_vec()).unwrap(),
            expected
        );
        assert_eq!(
            hash_bytes(Platform::N64, little.to_vec()).unwrap(),
            expected
        );
        assert_eq!(
            hash_bytes(Platform::N64, vec![0; 8]),
            None,
            "not an N64 ROM"
        );
    }

    #[test]
    fn handhelds_hash_the_whole_file_and_discs_are_not_covered() {
        assert_eq!(
            hash_bytes(Platform::Gba, b"rom".to_vec()).unwrap(),
            md5(b"rom")
        );
        let temp = tempfile::tempdir().unwrap();
        let disc = temp.path().join("game.iso");
        std::fs::write(&disc, b"disc").unwrap();
        assert_eq!(hash_rom(Platform::Ps2, &disc).unwrap(), None);
    }
}
