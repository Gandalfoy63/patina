//! Works out which platform a ROM or disc image belongs to.
//!
//! Many formats are shared (`iso` is used by six platforms), so Patina reads a
//! few kilobytes of the file: the ISO 9660 header and `SYSTEM.CNF` for
//! PlayStation discs, magic numbers for GameCube and Wii, the Sega headers.
//! Compressed images (`chd`, `cso`) cannot be read cheaply; for those, folder
//! names decide ("PS2", "PlayStation 2", the Patina layout).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use patina_core::platform::Platform;

/// What reading the file found.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Detection {
    pub platform: Option<Platform>,
    /// A disc serial such as `SLUS-20312`, when the disc has one.
    pub serial: Option<String>,
}

const ISO_SECTOR: u64 = 2048;
const RAW_SECTOR: u64 = 2352;
const PVD_SECTOR: u64 = 16;
/// Root folders and `SYSTEM.CNF` are tiny; never read more than this.
const MAX_DIRECTORY_BYTES: u32 = 64 * 1024;
const MAX_SYSTEM_CNF_BYTES: u32 = 4 * 1024;
const GAMECUBE_MAGIC: u32 = 0xC233_9F3D;
const WII_MAGIC: u32 = 0x5D1C_9EA3;

/// Sector layouts a disc image can use: plain 2048-byte sectors, or raw
/// 2352-byte sectors with the user data at 16 (Mode 1) or 24 (Mode 2 XA).
#[derive(Debug, Clone, Copy)]
struct Layout {
    sector: u64,
    data_offset: u64,
}

const LAYOUTS: [Layout; 3] = [
    Layout {
        sector: ISO_SECTOR,
        data_offset: 0,
    },
    Layout {
        sector: RAW_SECTOR,
        data_offset: 24,
    },
    Layout {
        sector: RAW_SECTOR,
        data_offset: 16,
    },
];

/// Reads `path` to find its platform. Returns an empty detection when the
/// content does not say; callers then use folder hints.
pub fn detect(path: &Path, extension: &str) -> Detection {
    let Ok(mut file) = File::open(path) else {
        return Detection::default();
    };
    match extension {
        "iso" | "bin" | "img" => detect_disc(&mut file),
        _ => Detection::default(),
    }
}

fn detect_disc(file: &mut File) -> Detection {
    if let Some(platform) = detect_nintendo_disc(file) {
        return Detection {
            platform: Some(platform),
            serial: None,
        };
    }
    if let Some(detection) = detect_iso9660(file) {
        return detection;
    }
    if let Some(platform) = detect_sega(file) {
        return Detection {
            platform: Some(platform),
            serial: None,
        };
    }
    Detection::default()
}

fn read_at(file: &mut File, offset: u64, length: usize) -> Option<Vec<u8>> {
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buffer = vec![0_u8; length];
    file.read_exact(&mut buffer).ok()?;
    Some(buffer)
}

fn detect_nintendo_disc(file: &mut File) -> Option<Platform> {
    let header = read_at(file, 0, 0x20)?;
    let word = |offset: usize| {
        u32::from_be_bytes(header[offset..offset + 4].try_into().expect("four bytes"))
    };
    if word(0x1C) == GAMECUBE_MAGIC {
        return Some(Platform::GameCube);
    }
    if word(0x18) == WII_MAGIC {
        return Some(Platform::Wii);
    }
    None
}

fn detect_sega(file: &mut File) -> Option<Platform> {
    // Saturn discs start with "SEGA SEGASATURN", at 0 or after a raw sector header.
    for offset in [0_u64, 16] {
        if read_at(file, offset, 15).as_deref() == Some(b"SEGA SEGASATURN") {
            return Some(Platform::Saturn);
        }
    }
    // Mega Drive cartridges carry "SEGA" at 0x100.
    let header = read_at(file, 0x100, 4)?;
    (&header == b"SEGA").then_some(Platform::Genesis)
}

fn detect_iso9660(file: &mut File) -> Option<Detection> {
    let (layout, descriptor) = LAYOUTS.iter().find_map(|layout| {
        let offset = PVD_SECTOR * layout.sector + layout.data_offset;
        let descriptor = read_at(file, offset, 2048)?;
        (&descriptor[0..6] == b"\x01CD001").then_some((*layout, descriptor))
    })?;

    let system_id = String::from_utf8_lossy(&descriptor[8..40])
        .trim()
        .to_owned();
    if system_id.starts_with("PSP GAME") {
        return Some(Detection {
            platform: Some(Platform::Psp),
            serial: None,
        });
    }

    // The root directory record sits at offset 156 of the volume descriptor.
    let root = &descriptor[156..156 + 34];
    let root_sector = u32::from_le_bytes(root[2..6].try_into().expect("four bytes"));
    let root_size =
        u32::from_le_bytes(root[10..14].try_into().expect("four bytes")).min(MAX_DIRECTORY_BYTES);
    let directory = read_extent(file, layout, root_sector, root_size)?;
    let (cnf_sector, cnf_size) = find_entry(&directory, "SYSTEM.CNF")?;
    let cnf = read_extent(file, layout, cnf_sector, cnf_size.min(MAX_SYSTEM_CNF_BYTES))?;
    Some(parse_system_cnf(&String::from_utf8_lossy(&cnf)))
}

/// Reads `size` bytes starting at `sector`, skipping raw sector headers.
fn read_extent(file: &mut File, layout: Layout, sector: u32, size: u32) -> Option<Vec<u8>> {
    let mut data = Vec::with_capacity(size as usize);
    let mut sector = u64::from(sector);
    while data.len() < size as usize {
        let wanted = (size as usize - data.len()).min(ISO_SECTOR as usize);
        data.extend(read_at(
            file,
            sector * layout.sector + layout.data_offset,
            wanted,
        )?);
        sector += 1;
    }
    Some(data)
}

/// Finds `name` in an ISO 9660 directory; returns its sector and size.
fn find_entry(directory: &[u8], name: &str) -> Option<(u32, u32)> {
    let mut offset = 0;
    while offset < directory.len() {
        let length = directory[offset] as usize;
        if length == 0 {
            // Records never cross a sector boundary: skip to the next sector.
            offset = (offset / ISO_SECTOR as usize + 1) * ISO_SECTOR as usize;
            continue;
        }
        let record = directory.get(offset..offset + length)?;
        let name_length = *record.get(32)? as usize;
        let entry_name = record.get(33..33 + name_length)?;
        let entry_name = String::from_utf8_lossy(entry_name);
        let bare = entry_name.split(';').next().unwrap_or_default();
        if bare.eq_ignore_ascii_case(name) {
            let sector = u32::from_le_bytes(record[2..6].try_into().ok()?);
            let size = u32::from_le_bytes(record[10..14].try_into().ok()?);
            return Some((sector, size));
        }
        offset += length;
    }
    None
}

/// `BOOT2 = cdrom0:\SLUS_203.12;1` is a PlayStation 2 disc, `BOOT = ...` a
/// PlayStation one. The serial is the executable name.
fn parse_system_cnf(text: &str) -> Detection {
    let mut platform = None;
    let mut serial = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_uppercase();
        let detected = match key.as_str() {
            "BOOT2" => Platform::Ps2,
            "BOOT" => Platform::Ps1,
            _ => continue,
        };
        platform = Some(detected);
        serial = serial_from_boot_path(value.trim());
        break;
    }
    Detection { platform, serial }
}

fn serial_from_boot_path(path: &str) -> Option<String> {
    let file = path.rsplit(['\\', '/', ':']).next()?;
    let file = file.split(';').next()?;
    let (prefix, number) = file.split_once('_')?;
    let digits: String = number.chars().filter(char::is_ascii_digit).collect();
    let is_valid =
        prefix.len() == 4 && prefix.chars().all(|c| c.is_ascii_alphabetic()) && digits.len() == 5;
    is_valid.then(|| format!("{}-{digits}", prefix.to_ascii_uppercase()))
}

/// A platform named by one of the folders above the file, such as `PS2`,
/// `PlayStation 2` or the Patina layout folder `ps2`.
pub fn platform_from_folders(path: &Path, candidates: &[Platform]) -> Option<Platform> {
    path.ancestors().skip(1).find_map(|folder| {
        let name = folder.file_name()?.to_string_lossy().to_ascii_lowercase();
        let name = name.replace(['_', '-'], " ");
        candidates
            .iter()
            .copied()
            .find(|platform| folder_names(*platform).contains(&name))
    })
}

fn folder_names(platform: Platform) -> Vec<String> {
    let info = platform.info();
    let mut names = vec![
        info.folder.to_owned(),
        info.name.to_ascii_lowercase(),
        info.short_name.to_ascii_lowercase(),
    ];
    let extra: &[&str] = match platform {
        Platform::Ps1 => &["psx", "playstation", "playstation 1", "ps one"],
        Platform::Ps2 => &["playstation 2", "playstation2"],
        Platform::Psp => &["playstation portable"],
        Platform::GameCube => &["gc", "ngc", "gamecube"],
        Platform::Genesis => &["megadrive", "mega drive", "sega genesis"],
        Platform::Saturn => &["sega saturn"],
        Platform::Dreamcast => &["sega dreamcast", "dc"],
        Platform::Xbox360 => &["xbox 360", "x360"],
        Platform::Switch => &["nintendo switch", "ns"],
        _ => &[],
    };
    names.extend(extra.iter().map(|name| (*name).to_owned()));
    names
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A minimal ISO 9660 image with one file in its root folder.
    pub(crate) fn iso_with_file(
        system_id: &str,
        name: &str,
        contents: &[u8],
        layout_raw: bool,
    ) -> Vec<u8> {
        let sectors = 20_u64;
        let (sector_size, data_offset) = if layout_raw {
            (RAW_SECTOR, 24)
        } else {
            (ISO_SECTOR, 0)
        };
        let mut image = vec![0_u8; (sectors * sector_size) as usize];
        let mut write_sector = |sector: u64, data: &[u8]| {
            let start = (sector * sector_size + data_offset) as usize;
            image[start..start + data.len()].copy_from_slice(data);
        };

        let mut descriptor = vec![0_u8; 2048];
        descriptor[0..6].copy_from_slice(b"\x01CD001");
        let mut id = [b' '; 32];
        id[..system_id.len()].copy_from_slice(system_id.as_bytes());
        descriptor[8..40].copy_from_slice(&id);
        let root = directory_record(18, 2048, b"\0");
        descriptor[156..156 + root.len()].copy_from_slice(&root);
        write_sector(16, &descriptor);

        let file_name = format!("{name};1");
        let mut directory = directory_record(18, 2048, b"\0");
        directory.extend(directory_record(18, 2048, b"\x01"));
        directory.extend(directory_record(
            19,
            contents.len() as u32,
            file_name.as_bytes(),
        ));
        write_sector(18, &directory);
        write_sector(19, contents);
        image
    }

    fn directory_record(sector: u32, size: u32, name: &[u8]) -> Vec<u8> {
        let length = 33 + name.len() + (name.len() + 1) % 2;
        let mut record = vec![0_u8; length];
        record[0] = length as u8;
        record[2..6].copy_from_slice(&sector.to_le_bytes());
        record[6..10].copy_from_slice(&sector.to_be_bytes());
        record[10..14].copy_from_slice(&size.to_le_bytes());
        record[14..18].copy_from_slice(&size.to_be_bytes());
        record[32] = name.len() as u8;
        record[33..33 + name.len()].copy_from_slice(name);
        record
    }

    fn detect_bytes(bytes: &[u8], extension: &str) -> Detection {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(format!("game.{extension}"));
        std::fs::write(&path, bytes).unwrap();
        detect(&path, extension)
    }

    #[test]
    fn reads_a_playstation_2_serial() {
        let image = iso_with_file(
            "PLAYSTATION",
            "SYSTEM.CNF",
            b"BOOT2 = cdrom0:\\SLUS_203.12;1\r\nVER = 1.00\r\n",
            false,
        );
        let detection = detect_bytes(&image, "iso");
        assert_eq!(detection.platform, Some(Platform::Ps2));
        assert_eq!(detection.serial.as_deref(), Some("SLUS-20312"));
    }

    #[test]
    fn reads_a_raw_playstation_disc() {
        let image = iso_with_file(
            "PLAYSTATION",
            "SYSTEM.CNF",
            b"BOOT = cdrom:\\SCES_003.44;1\r\n",
            true,
        );
        let detection = detect_bytes(&image, "bin");
        assert_eq!(detection.platform, Some(Platform::Ps1));
        assert_eq!(detection.serial.as_deref(), Some("SCES-00344"));
    }

    #[test]
    fn recognizes_psp_gamecube_wii_and_sega() {
        let psp = iso_with_file("PSP GAME", "UMD_DATA.BIN", b"x", false);
        assert_eq!(detect_bytes(&psp, "iso").platform, Some(Platform::Psp));

        let mut gamecube = vec![0_u8; 0x40];
        gamecube[0x1C..0x20].copy_from_slice(&GAMECUBE_MAGIC.to_be_bytes());
        assert_eq!(
            detect_bytes(&gamecube, "iso").platform,
            Some(Platform::GameCube)
        );

        let mut wii = vec![0_u8; 0x40];
        wii[0x18..0x1C].copy_from_slice(&WII_MAGIC.to_be_bytes());
        assert_eq!(detect_bytes(&wii, "iso").platform, Some(Platform::Wii));

        let mut saturn = b"SEGA SEGASATURN ".to_vec();
        saturn.resize(0x200, 0);
        assert_eq!(
            detect_bytes(&saturn, "bin").platform,
            Some(Platform::Saturn)
        );

        let mut genesis = vec![0_u8; 0x200];
        genesis[0x100..0x104].copy_from_slice(b"SEGA");
        assert_eq!(
            detect_bytes(&genesis, "bin").platform,
            Some(Platform::Genesis)
        );
    }

    #[test]
    fn says_nothing_about_unknown_content() {
        assert_eq!(detect_bytes(&[0_u8; 100_000], "iso"), Detection::default());
    }

    #[test]
    fn uses_folder_names_when_content_does_not_say() {
        let both = [Platform::Ps2, Platform::Psp];
        assert_eq!(
            platform_from_folders(Path::new("/roms/PS2/game.chd"), &both),
            Some(Platform::Ps2)
        );
        assert_eq!(
            platform_from_folders(Path::new("/roms/PlayStation 2/Disc/game.chd"), &both),
            Some(Platform::Ps2)
        );
        assert_eq!(
            platform_from_folders(Path::new("/lib/psp/cso/Game/game.cso"), &both),
            Some(Platform::Psp)
        );
        assert_eq!(
            platform_from_folders(Path::new("/roms/misc/game.chd"), &both),
            None
        );
    }

    #[test]
    fn reads_serials_from_boot_paths() {
        assert_eq!(
            serial_from_boot_path("cdrom0:\\SLES_523.98;1").as_deref(),
            Some("SLES-52398")
        );
        assert_eq!(serial_from_boot_path("cdrom0:\\GAME.ELF;1"), None);
    }
}
