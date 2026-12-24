//! What a console game says about itself: Switch packages, PlayStation
//! `PARAM.SFO` and packages, Wii U `meta.xml`. Only headers are read, never
//! keys or encrypted content.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use patina_core::platform::Platform;

/// Text files and tables larger than this are not what they claim to be.
const MAX_TABLE_BYTES: u64 = 1024 * 1024;
const MAX_PACKAGE_FILES: u32 = 4096;
const PFS_ENTRY_BYTES: usize = 24;
/// Where a cartridge image's header is, and its unit of size.
const CARTRIDGE_HEADER: u64 = 0x100;
const CARTRIDGE_PAGE: u64 = 0x200;
const CONTENT_ID_BYTES: usize = 36;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitlePart {
    Game,
    Update,
    Dlc,
}

/// Whether a Switch title id is a game, its update (`...800`) or DLC, and
/// the id of the game.
pub fn switch_title(title_id: &str) -> Option<(TitlePart, String)> {
    let base = crate::rom_folder::switch_base_id(title_id)?;
    let part = if title_id.ends_with("000") && base.eq_ignore_ascii_case(title_id) {
        TitlePart::Game
    } else if title_id.ends_with("800") {
        TitlePart::Update
    } else {
        TitlePart::Dlc
    };
    Some((part, base))
}

/// What the header of a Switch file says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SwitchFile {
    /// From the ticket's name, when the package has one.
    pub title_id: Option<String>,
    /// The file is as long as its header says.
    pub is_whole: bool,
}

fn number_at(bytes: &[u8], offset: usize) -> Option<u32> {
    let bytes = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

fn long_at(bytes: &[u8], offset: usize) -> Option<u64> {
    let bytes = bytes.get(offset..offset + 8)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}

fn read_at(file: &mut File, offset: u64, length: usize) -> std::io::Result<Vec<u8>> {
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = vec![0; length];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn text_at(bytes: &[u8], offset: usize) -> Option<String> {
    let rest = bytes.get(offset..)?;
    let end = rest
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(rest.len());
    Some(String::from_utf8_lossy(&rest[..end]).into_owned())
}

/// Reads an `nsp`, `nsz`, `xci` or `xcz` header. `None` when it is not one.
/// Blocking.
pub fn switch_file(path: &Path) -> Option<SwitchFile> {
    let mut file = File::open(path).ok()?;
    let length = file.metadata().ok()?.len();
    let start = read_at(&mut file, 0, 16).ok()?;
    if &start[..4] != b"PFS0" {
        return cartridge(&mut file, path, length);
    }
    let count = number_at(&start, 4)?;
    let names_length = number_at(&start, 8)?;
    if count > MAX_PACKAGE_FILES || u64::from(names_length) > MAX_TABLE_BYTES {
        return None;
    }
    let entries_length = usize::try_from(count).ok()? * PFS_ENTRY_BYTES;
    let table_length = entries_length + usize::try_from(names_length).ok()?;
    let Ok(table) = read_at(&mut file, 16, table_length) else {
        // Cut before its own table ends.
        return Some(SwitchFile::default());
    };
    let (entries, names) = table.split_at(entries_length);
    let data_start = 16 + table_length as u64;
    let mut end = data_start;
    let mut title_id = None;
    for entry in entries.as_chunks::<PFS_ENTRY_BYTES>().0 {
        let offset = long_at(entry, 0)?;
        let size = long_at(entry, 8)?;
        end = end.max(data_start.checked_add(offset)?.checked_add(size)?);
        let name = text_at(names, usize::try_from(number_at(entry, 16)?).ok()?)?;
        let ticket = name.strip_suffix(".tik").and_then(|id| id.get(..16));
        if let Some(id) = ticket.filter(|id| crate::rom_folder::is_switch_title_id(id)) {
            title_id = Some(id.to_ascii_uppercase());
        }
    }
    Some(SwitchFile {
        title_id,
        is_whole: count > 0 && length >= end,
    })
}

/// The names of the files in an `nsp` package, from its table. `None` when
/// it is not one. Blocking.
pub fn switch_package_files(path: &Path) -> Option<Vec<String>> {
    let mut file = File::open(path).ok()?;
    let start = read_at(&mut file, 0, 16).ok()?;
    let count = number_at(&start, 4)?;
    let names_length = number_at(&start, 8)?;
    if &start[..4] != b"PFS0"
        || count > MAX_PACKAGE_FILES
        || u64::from(names_length) > MAX_TABLE_BYTES
    {
        return None;
    }
    let entries_length = usize::try_from(count).ok()? * PFS_ENTRY_BYTES;
    let table_length = entries_length + usize::try_from(names_length).ok()?;
    let table = read_at(&mut file, 16, table_length).ok()?;
    let (entries, names) = table.split_at(entries_length);
    entries
        .as_chunks::<PFS_ENTRY_BYTES>()
        .0
        .iter()
        .map(|entry| text_at(names, usize::try_from(number_at(entry, 16)?).ok()?))
        .collect()
}

fn cartridge(file: &mut File, path: &Path, length: u64) -> Option<SwitchFile> {
    let header = read_at(file, CARTRIDGE_HEADER, 0x20).ok()?;
    if &header[..4] != b"HEAD" {
        return None;
    }
    let end = (u64::from(number_at(&header, 0x18)?) + 1) * CARTRIDGE_PAGE;
    // A compressed image keeps the header of the original.
    let is_compressed = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("xcz"));
    Some(SwitchFile {
        title_id: None,
        is_whole: is_compressed || length >= end,
    })
}

/// The texts of a `PARAM.SFO`. Blocking.
pub fn param_sfo(path: &Path) -> Option<HashMap<String, String>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(MAX_TABLE_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    parse_sfo(&bytes)
}

fn parse_sfo(bytes: &[u8]) -> Option<HashMap<String, String>> {
    const TEXT_FORMAT: u16 = 0x0204;
    if bytes.get(..4)? != b"\0PSF" {
        return None;
    }
    let keys = usize::try_from(number_at(bytes, 8)?).ok()?;
    let data = usize::try_from(number_at(bytes, 12)?).ok()?;
    let count = usize::try_from(number_at(bytes, 16)?).ok()?;
    let mut texts = HashMap::new();
    for entry in bytes.get(20..)?.as_chunks::<16>().0.iter().take(count) {
        let key = usize::from(u16::from_le_bytes([entry[0], entry[1]]));
        let format = u16::from_le_bytes([entry[2], entry[3]]);
        if format != TEXT_FORMAT {
            continue;
        }
        let length = usize::try_from(number_at(entry, 4)?).ok()?;
        let offset = data.checked_add(usize::try_from(number_at(entry, 12)?).ok()?)?;
        let value = bytes.get(offset..offset.checked_add(length)?)?;
        texts.insert(text_at(bytes, keys.checked_add(key)?)?, text_at(value, 0)?);
    }
    Some(texts)
}

/// The platform and content id of a PlayStation package, such as
/// `UP0001-NPUB30162_00-GAME000000000000`. Blocking.
pub fn playstation_package(path: &Path) -> Option<(Platform, String)> {
    let mut file = File::open(path).ok()?;
    let header = read_at(&mut file, 0, 0x80).ok()?;
    let (platform, offset) = match &header[..4] {
        // The second kind of the same container is a PSP or Vita package.
        b"\x7FPKG" if header[6..8] == [0, 1] => (Platform::Ps3, 0x30),
        b"\x7FCNT" => (Platform::Ps4, 0x40),
        _ => return None,
    };
    let id = text_at(&header[offset..offset + CONTENT_ID_BYTES], 0)?;
    title_of_content(&id).is_some().then_some((platform, id))
}

/// `UP0001-NPUB30162_00-...` is for the title `NPUB30162`.
pub fn title_of_content(content_id: &str) -> Option<&str> {
    let title = content_id.split('-').nth(1)?.split('_').next()?;
    let (letters, digits) = title.split_at_checked(4)?;
    let is_title = letters.bytes().all(|byte| byte.is_ascii_uppercase())
        && digits.len() == 5
        && digits.bytes().all(|byte| byte.is_ascii_digit());
    is_title.then_some(title)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WiiUTitle {
    /// 16 hex digits.
    pub title_id: String,
    pub name: Option<String>,
    pub version: Option<String>,
}

impl WiiUTitle {
    /// `None` for system titles and demos.
    pub fn part(&self) -> Option<TitlePart> {
        match self.title_id.get(..8)? {
            "00050000" => Some(TitlePart::Game),
            "0005000E" => Some(TitlePart::Update),
            "0005000C" => Some(TitlePart::Dlc),
            _ => None,
        }
    }

    /// The same for a game, its update and its DLC.
    pub fn game_id(&self) -> String {
        format!("00050000{}", &self.title_id[8..])
    }
}

/// Reads a Wii U title's `meta/meta.xml`. Blocking.
pub fn wii_u_title(path: &Path) -> Option<WiiUTitle> {
    let mut text = String::new();
    File::open(path)
        .ok()?
        .take(MAX_TABLE_BYTES)
        .read_to_string(&mut text)
        .ok()?;
    parse_wii_u(&text)
}

fn parse_wii_u(text: &str) -> Option<WiiUTitle> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_str(text);
    let mut element = String::new();
    let mut values: HashMap<String, String> = HashMap::new();
    loop {
        match reader.read_event().ok()? {
            Event::Start(start) => {
                element = start.local_name().as_ref().to_owned();
            }
            Event::Text(content) => {
                values
                    .entry(element.clone())
                    .or_default()
                    .push_str(&content.xml10_content());
            }
            Event::GeneralRef(reference) => {
                values
                    .entry(element.clone())
                    .or_default()
                    .push_str(&crate::xml::resolve_reference(&reference));
            }
            Event::End(_) => element.clear(),
            Event::Eof => break,
            _ => {}
        }
    }
    let title_id = values.get("title_id")?.trim().to_ascii_uppercase();
    let is_id = title_id.len() == 16 && title_id.bytes().all(|byte| byte.is_ascii_hexdigit());
    let name = values
        .get("longname_en")
        .filter(|name| !name.trim().is_empty())
        .or_else(|| values.get("longname_ja"))
        .map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|name| !name.is_empty());
    is_id.then(|| WiiUTitle {
        title_id,
        name,
        version: values
            .get("title_version")
            .map(|text| text.trim().to_owned()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(names: &[&str], data: usize, cut: usize) -> Vec<u8> {
        let mut table = Vec::new();
        let mut entries = Vec::new();
        for name in names {
            entries.extend((0_u64).to_le_bytes());
            entries.extend((data as u64).to_le_bytes());
            entries.extend((table.len() as u32).to_le_bytes());
            entries.extend([0; 4]);
            table.extend(name.as_bytes());
            table.push(0);
        }
        let mut bytes = b"PFS0".to_vec();
        bytes.extend((names.len() as u32).to_le_bytes());
        bytes.extend((table.len() as u32).to_le_bytes());
        bytes.extend([0; 4]);
        bytes.extend(entries);
        bytes.extend(table);
        bytes.extend(vec![7; data - cut]);
        bytes
    }

    fn read<T>(bytes: &[u8], name: &str, read: impl Fn(&Path) -> Option<T>) -> Option<T> {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        read(&path)
    }

    #[test]
    fn reads_a_switch_package_and_sees_when_it_is_cut() {
        let ticket = "0100f2c0115b60000000000000000003.tik";
        let whole = package(&["a.nca", ticket], 64, 0);
        let found = read(&whole, "game.nsp", switch_file).unwrap();
        assert_eq!(found.title_id.as_deref(), Some("0100F2C0115B6000"));
        assert!(found.is_whole);
        let cut = package(&["a.nca", ticket], 64, 1);
        assert!(!read(&cut, "game.nsp", switch_file).unwrap().is_whole);
        assert_eq!(read(b"not a package at all", "game.nsp", switch_file), None);
    }

    #[test]
    fn tells_a_switch_game_from_its_update_and_dlc() {
        let base = "0100F2C0115B6000".to_owned();
        for (id, part) in [
            ("0100F2C0115B6000", TitlePart::Game),
            ("0100F2C0115B6800", TitlePart::Update),
            ("0100F2C0115B7001", TitlePart::Dlc),
            ("0100F2C0115B7064", TitlePart::Dlc),
        ] {
            assert_eq!(switch_title(id), Some((part, base.clone())), "{id}");
        }
    }

    #[test]
    fn reads_param_sfo() {
        let (keys, data) = (b"TITLE\0TITLE_ID\0", b"Patina Quest\0BLES01234\0");
        let mut bytes = b"\0PSF\x01\x01\0\0".to_vec();
        bytes.extend((20_u32 + 32).to_le_bytes());
        bytes.extend((20_u32 + 32 + keys.len() as u32).to_le_bytes());
        bytes.extend(2_u32.to_le_bytes());
        for (key, length, offset) in [(0_u16, 13_u32, 0_u32), (6, 10, 13)] {
            bytes.extend(key.to_le_bytes());
            bytes.extend(0x0204_u16.to_le_bytes());
            bytes.extend(length.to_le_bytes());
            bytes.extend(length.to_le_bytes());
            bytes.extend(offset.to_le_bytes());
        }
        bytes.extend(keys);
        bytes.extend(data);
        let texts = parse_sfo(&bytes).unwrap();
        assert_eq!(texts["TITLE"], "Patina Quest");
        assert_eq!(texts["TITLE_ID"], "BLES01234");
        assert_eq!(parse_sfo(&bytes[..40]), None);
    }

    #[test]
    fn reads_package_content_ids() {
        let id = b"UP0001-NPUB30162_00-PATINA0000000000";
        let mut bytes = vec![0; 0x80];
        bytes[..8].copy_from_slice(b"\x7FPKG\x80\0\0\x01");
        bytes[0x30..0x30 + 36].copy_from_slice(id);
        let (platform, found) = read(&bytes, "a.pkg", playstation_package).unwrap();
        assert_eq!(platform, Platform::Ps3);
        assert_eq!(title_of_content(&found), Some("NPUB30162"));
        assert_eq!(title_of_content("holiday-photos"), None);
        assert_eq!(read(&[0; 0x80], "a.pkg", playstation_package), None);
    }

    #[test]
    fn reads_a_wii_u_title() {
        let title = parse_wii_u(
            "<?xml version=\"1.0\"?><menu><title_version type=\"unsignedInt\">0</title_version>\
             <title_id type=\"hexBinary\" length=\"8\">000500001010ec00</title_id>\
             <longname_en type=\"string\">Patina\nKart &amp; Co</longname_en></menu>",
        )
        .unwrap();
        assert_eq!(title.name.as_deref(), Some("Patina Kart & Co"));
        assert_eq!(title.part(), Some(TitlePart::Game));
        let update = WiiUTitle {
            title_id: "0005000E1010EC00".to_owned(),
            ..title.clone()
        };
        assert_eq!(update.part(), Some(TitlePart::Update));
        assert_eq!(update.game_id(), title.title_id);
    }
}
