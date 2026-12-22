//! Box art, scans and manuals from ScreenScraper, looked up through the
//! Depot (section 8.16). The Depot holds the ScreenScraper accounts and
//! fetches every file; launchers see only media ids.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::platform::Platform;
use crate::save_states::is_valid_crc32;

/// The longest ROM file name sent along, which ScreenScraper uses as a hint.
pub const MAX_FILE_NAME_CHARS: usize = 255;
pub const MAX_SERIAL_CHARS: usize = 32;

/// ScreenScraper's system ids for the platforms that run ROMs.
pub fn screenscraper_system(platform: Platform) -> Option<u32> {
    Some(match platform {
        Platform::Genesis => 1,
        Platform::Nes => 3,
        Platform::Snes => 4,
        Platform::Gb => 9,
        Platform::Gbc => 10,
        Platform::Gba => 12,
        Platform::GameCube => 13,
        Platform::N64 => 14,
        Platform::Nds => 15,
        Platform::Wii => 16,
        Platform::N3ds => 17,
        Platform::WiiU => 18,
        Platform::Saturn => 22,
        Platform::Dreamcast => 23,
        Platform::Xbox360 => 33,
        Platform::Ps1 => 57,
        Platform::Ps2 => 58,
        Platform::Ps3 => 59,
        Platform::Psp => 61,
        Platform::Switch => 225,
        Platform::Pc | Platform::Ps4 | Platform::Ps5 | Platform::XboxSeries => return None,
    })
}

/// `GET /api/v1/scans` query: the game file the launcher has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScanQuery {
    pub platform: Platform,
    /// CRC-32 of the ROM, 8 lowercase hex digits.
    pub rom_crc32: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    pub file_name: String,
    /// A disc serial, when the launcher read one.
    #[serde(default)]
    pub serial: Option<String>,
}

impl ScanQuery {
    pub fn problem(&self) -> Option<&'static str> {
        if screenscraper_system(self.platform).is_none() {
            return Some("ScreenScraper has no artwork for this platform.");
        }
        if !is_valid_crc32(&self.rom_crc32) {
            return Some("The game file checksum is not valid.");
        }
        if self.size_bytes == 0 {
            return Some("The game file is empty.");
        }
        let name = self.file_name.trim();
        if name.is_empty()
            || name.chars().count() > MAX_FILE_NAME_CHARS
            || name
                .chars()
                .any(|character| character.is_control() || character == '/' || character == '\\')
        {
            return Some("The game file name is not valid.");
        }
        let is_serial_ok = self.serial.as_deref().is_none_or(|serial| {
            !serial.is_empty()
                && serial.len() <= MAX_SERIAL_CHARS
                && serial.chars().all(|character| {
                    character.is_ascii_alphanumeric() || character == '-' || character == '_'
                })
        });
        if !is_serial_ok {
            return Some("The disc serial is not valid.");
        }
        None
    }
}

/// What a medium shows, from ScreenScraper's media types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ScanKind {
    BoxFront,
    BoxBack,
    BoxSide,
    Box3d,
    /// The unfolded box, front, spine and back.
    BoxTexture,
    BoxScan,
    /// The cartridge or disc.
    SupportScan,
    SupportTexture,
    Manual,
    /// The game's logo.
    Wheel,
}

impl ScanKind {
    /// From ScreenScraper's `type` value.
    pub fn from_screenscraper(value: &str) -> Option<Self> {
        Some(match value {
            "box-2D" => Self::BoxFront,
            "box-2D-back" => Self::BoxBack,
            "box-2D-side" => Self::BoxSide,
            "box-3D" => Self::Box3d,
            "box-texture" => Self::BoxTexture,
            "box-scan" => Self::BoxScan,
            "support-scan" => Self::SupportScan,
            "support-texture" => Self::SupportTexture,
            "manuel" => Self::Manual,
            "wheel" | "wheel-hd" => Self::Wheel,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::BoxFront => "box_front",
            Self::BoxBack => "box_back",
            Self::BoxSide => "box_side",
            Self::Box3d => "box3d",
            Self::BoxTexture => "box_texture",
            Self::BoxScan => "box_scan",
            Self::SupportScan => "support_scan",
            Self::SupportTexture => "support_texture",
            Self::Manual => "manual",
            Self::Wheel => "wheel",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [
            Self::BoxFront,
            Self::BoxBack,
            Self::BoxSide,
            Self::Box3d,
            Self::BoxTexture,
            Self::BoxScan,
            Self::SupportScan,
            Self::SupportTexture,
            Self::Manual,
            Self::Wheel,
        ]
        .into_iter()
        .find(|kind| kind.as_str() == value)
    }
}

/// The file formats the Depot passes on; anything else is skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ScanFormat {
    Png,
    Jpg,
    Pdf,
}

impl ScanFormat {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "png" => Some(Self::Png),
            "jpg" | "jpeg" => Some(Self::Jpg),
            "pdf" => Some(Self::Pdf),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Pdf => "pdf",
        }
    }

    pub fn content_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpg => "image/jpeg",
            Self::Pdf => "application/pdf",
        }
    }

    /// The file starts the way this format does.
    pub fn matches(self, start: &[u8]) -> bool {
        match self {
            Self::Png => start.starts_with(b"\x89PNG\r\n\x1a\n"),
            Self::Jpg => start.starts_with(&[0xFF, 0xD8, 0xFF]),
            Self::Pdf => start.starts_with(b"%PDF-"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ScanMedia {
    #[ts(type = "number")]
    pub id: i64,
    pub kind: ScanKind,
    /// ScreenScraper's region code, such as `us`, `eu`, `jp` or `wor`.
    pub region: String,
    pub format: ScanFormat,
}

/// Why ScreenScraper gave nothing this time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ScanUnavailable {
    /// The account's daily quota is used up.
    QuotaReached,
    /// ScreenScraper is closed or overloaded for now.
    Closed,
    /// ScreenScraper refused the Depot's accounts. The owner checks them.
    Refused,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(export)]
pub enum ScanLookup {
    /// The Depot owner has not set ScreenScraper up.
    NotConfigured,
    NotFound,
    Unavailable {
        reason: ScanUnavailable,
    },
    Found {
        title: String,
        media: Vec<ScanMedia>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> ScanQuery {
        ScanQuery {
            platform: Platform::Snes,
            rom_crc32: "2d206bf7".to_owned(),
            size_bytes: 4_194_304,
            file_name: "Chrono Trigger (USA).sfc".to_owned(),
            serial: None,
        }
    }

    #[test]
    fn queries_need_a_platform_with_roms_and_a_clean_file_name() {
        assert_eq!(query().problem(), None);
        let pc = ScanQuery {
            platform: Platform::Pc,
            ..query()
        };
        assert!(pc.problem().is_some());
        let path = ScanQuery {
            file_name: "../etc/passwd".to_owned(),
            ..query()
        };
        assert!(path.problem().is_some());
        let serial = ScanQuery {
            serial: Some("SLUS 20062&x=1".to_owned()),
            ..query()
        };
        assert!(serial.problem().is_some());
    }

    #[test]
    fn kinds_and_formats_round_trip() {
        assert_eq!(
            ScanKind::from_screenscraper("manuel"),
            Some(ScanKind::Manual)
        );
        assert_eq!(ScanKind::from_screenscraper("ss"), None);
        assert_eq!(
            ScanKind::parse(ScanKind::Box3d.as_str()),
            Some(ScanKind::Box3d)
        );
        assert!(ScanFormat::Pdf.matches(b"%PDF-1.4"));
        assert!(!ScanFormat::Png.matches(b"NOMEDIA"));
    }
}
