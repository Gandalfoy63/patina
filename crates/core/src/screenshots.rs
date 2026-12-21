//! Screenshots a person keeps on the Depot, from any of their launchers.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One picture, as large as a 4K PNG gets.
pub const MAX_SCREENSHOT_BYTES: u64 = 40 * 1024 * 1024;
/// What one person may keep on the Depot in all.
pub const MAX_SCREENSHOT_STORAGE_BYTES: i64 = 4 * 1024 * 1024 * 1024;
pub const SCREENSHOT_CHECKSUM_HEADER: &str = "x-patina-sha256";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Webp,
}

impl ImageFormat {
    /// The format from the first bytes; a name or extension is not trusted.
    pub fn sniff(header: &[u8]) -> Option<Self> {
        if header.starts_with(b"\x89PNG\r\n\x1a\n") {
            Some(Self::Png)
        } else if header.starts_with(&[0xff, 0xd8, 0xff]) {
            Some(Self::Jpeg)
        } else if header.len() >= 12 && &header[..4] == b"RIFF" && &header[8..12] == b"WEBP" {
            Some(Self::Webp)
        } else {
            None
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
        }
    }

    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension {
            "png" => Some(Self::Png),
            "jpg" => Some(Self::Jpeg),
            "webp" => Some(Self::Webp),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotScreenshot {
    pub id: String,
    pub game_key: String,
    /// When the picture was taken, by the uploading device's clock.
    #[ts(type = "number")]
    pub taken_at: i64,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub format: ImageFormat,
    /// SHA-256 of the file, so a launcher knows what it already has.
    pub checksum: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UploadScreenshotQuery {
    pub game_key: String,
    #[ts(type = "number")]
    pub taken_at: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_images_by_content() {
        assert_eq!(
            ImageFormat::sniff(b"\x89PNG\r\n\x1a\nrest"),
            Some(ImageFormat::Png)
        );
        assert_eq!(
            ImageFormat::sniff(&[0xff, 0xd8, 0xff, 0xe0]),
            Some(ImageFormat::Jpeg)
        );
        assert_eq!(
            ImageFormat::sniff(b"RIFF\0\0\0\0WEBPVP8 "),
            Some(ImageFormat::Webp)
        );
        assert_eq!(ImageFormat::sniff(b"<svg onload=alert(1)>"), None);
        assert_eq!(ImageFormat::sniff(b""), None);
        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::Webp] {
            assert_eq!(
                ImageFormat::from_extension(format.extension()),
                Some(format)
            );
        }
    }
}
