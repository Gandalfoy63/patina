//! Emulator data people share through the Depot (section 8.14): shader
//! caches per game and emulator version, and per-game emulator settings with
//! variants per kind of hardware. Both are data only: caches are archives
//! the launcher unpacks with the usual checks, settings are key and value
//! pairs the launcher writes into the emulator's own settings file. Neither
//! can carry a script or a program.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Header carrying the BLAKE3 checksum (lowercase hex) of an uploaded cache.
pub const SHADER_CACHE_CHECKSUM_HEADER: &str = "x-patina-blake3";

pub const MAX_TITLE_CHARS: usize = 100;
pub const MAX_NOTES_CHARS: usize = 2000;
pub const MAX_VARIANTS: usize = 4;
pub const MAX_SETTINGS: usize = 200;
const MAX_ID_CHARS: usize = 32;
const MAX_VERSION_CHARS: usize = 64;
const MAX_SERIAL_CHARS: usize = 16;
const MAX_SETTING_NAME_CHARS: usize = 128;
const MAX_SETTING_VALUE_CHARS: usize = 1024;
const BLAKE3_HEX_CHARS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

impl GpuVendor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Nvidia => "nvidia",
            Self::Amd => "amd",
            Self::Intel => "intel",
            Self::Other => "other",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "nvidia" => Some(Self::Nvidia),
            "amd" => Some(Self::Amd),
            "intel" => Some(Self::Intel),
            "other" => Some(Self::Other),
            _ => None,
        }
    }
}

/// A GPU as far as a driver-specific cache cares: its vendor and the
/// driver family that built the cache, such as `nvidia`, `amdgpu`, `i915`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GpuFamily {
    pub vendor: GpuVendor,
    pub driver: String,
}

/// The kinds of computer a settings variant targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum HardwarePreset {
    SteamDeck,
    LowEnd,
    HighEnd,
}

impl HardwarePreset {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SteamDeck => "steam_deck",
            Self::LowEnd => "low_end",
            Self::HighEnd => "high_end",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::SteamDeck, Self::LowEnd, Self::HighEnd]
            .into_iter()
            .find(|preset| preset.as_str() == text)
    }
}

/// Query of `POST /api/v1/shader-caches`; the body is the cache archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShaderCacheUpload {
    pub emulator_id: String,
    pub emulator_version: String,
    /// The game's serial: a Switch title id or a disc serial.
    pub serial: String,
    /// Set when the cache only works with the GPU family that built it.
    pub gpu_vendor: Option<GpuVendor>,
    pub gpu_driver: Option<String>,
}

/// Query of `GET /api/v1/shader-caches`: the caches that fit this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShaderCacheQuery {
    pub emulator_id: String,
    pub emulator_version: String,
    pub serial: String,
    pub gpu_vendor: GpuVendor,
    pub gpu_driver: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShaderCache {
    #[ts(type = "number")]
    pub id: i64,
    pub emulator_id: String,
    pub emulator_version: String,
    pub serial: String,
    /// `None`: the cache works on any GPU.
    pub gpu: Option<GpuFamily>,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub blake3: String,
    pub uploader_name: String,
    pub is_mine: bool,
    #[ts(type = "number")]
    pub created_at: i64,
}

/// One setting in the emulator's settings file. `section` is the INI
/// section, empty for formats without sections (RetroArch).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConfigSetting {
    pub section: String,
    pub key: String,
    pub value: String,
}

/// The settings for one kind of computer; `preset: None` fits any.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ConfigVariant {
    pub preset: Option<HardwarePreset>,
    pub settings: Vec<ConfigSetting>,
}

/// `POST /api/v1/emulator-configs` and `PUT /api/v1/emulator-configs/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewEmulatorConfig {
    pub emulator_id: String,
    pub serial: String,
    pub title: String,
    pub notes: String,
    pub variants: Vec<ConfigVariant>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmulatorConfig {
    #[ts(type = "number")]
    pub id: i64,
    pub emulator_id: String,
    pub serial: String,
    pub title: String,
    pub notes: String,
    pub variants: Vec<ConfigVariant>,
    pub author_name: String,
    pub is_mine: bool,
    pub positive: u32,
    pub negative: u32,
    /// This person's rating: `Some(true)` up, `Some(false)` down.
    pub my_rating: Option<bool>,
    #[ts(type = "number")]
    pub updated_at: i64,
}

fn is_slug(text: &str, max_chars: usize) -> bool {
    !text.is_empty()
        && text.len() <= max_chars
        && text.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}

/// An emulator id from the registry, such as `eden` or `pcsx2`.
pub fn is_valid_emulator_id(id: &str) -> bool {
    is_slug(id, MAX_ID_CHARS)
}

/// A driver family such as `nvidia`, `amdgpu` or `i915`.
pub fn is_valid_gpu_driver(driver: &str) -> bool {
    is_slug(driver, MAX_ID_CHARS)
}

/// A version such as `0.0.4`, `v2.3.412` or `1.2.0+rc1`.
pub fn is_valid_emulator_version(version: &str) -> bool {
    !version.is_empty()
        && version.len() <= MAX_VERSION_CHARS
        && version
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || ".-_+".contains(character))
}

/// A Switch title id (16 hex digits) or a disc serial such as SLUS-20312.
pub fn is_valid_serial(serial: &str) -> bool {
    !serial.is_empty()
        && serial.len() <= MAX_SERIAL_CHARS
        && serial
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

pub fn is_valid_blake3(checksum: &str) -> bool {
    checksum.len() == BLAKE3_HEX_CHARS
        && checksum
            .chars()
            .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character))
}

/// A section or key: printable, and nothing that would break an INI or
/// RetroArch line (`=`, brackets, quotes, `#`, `;`).
fn is_valid_setting_name(name: &str, may_be_empty: bool) -> bool {
    (may_be_empty || !name.is_empty())
        && name.len() <= MAX_SETTING_NAME_CHARS
        && name.trim() == name
        && name.chars().all(|character| {
            (character.is_ascii_graphic() || character == ' ') && !"=[]\"#;".contains(character)
        })
}

/// A value: one line without control characters or double quotes.
fn is_valid_setting_value(value: &str) -> bool {
    value.chars().count() <= MAX_SETTING_VALUE_CHARS
        && value
            .chars()
            .all(|character| !character.is_control() && character != '"')
}

pub fn is_valid_setting(setting: &ConfigSetting) -> bool {
    is_valid_setting_name(&setting.section, true)
        && is_valid_setting_name(&setting.key, false)
        && is_valid_setting_value(&setting.value)
}

/// Titles, notes, at most one variant per preset, and valid settings.
pub fn is_valid_config(config: &NewEmulatorConfig) -> bool {
    let title = config.title.trim();
    let mut presets = Vec::new();
    for variant in &config.variants {
        if presets.contains(&variant.preset) {
            return false;
        }
        presets.push(variant.preset);
    }
    is_valid_emulator_id(&config.emulator_id)
        && is_valid_serial(&config.serial)
        && !title.is_empty()
        && title.chars().count() <= MAX_TITLE_CHARS
        && config.notes.chars().count() <= MAX_NOTES_CHARS
        && !config.variants.is_empty()
        && config.variants.len() <= MAX_VARIANTS
        && config.variants.iter().all(|variant| {
            !variant.settings.is_empty()
                && variant.settings.len() <= MAX_SETTINGS
                && variant.settings.iter().all(is_valid_setting)
        })
}

/// The variant for this computer: its own preset first, then the one for
/// any hardware.
pub fn pick_variant(variants: &[ConfigVariant], preset: HardwarePreset) -> Option<&ConfigVariant> {
    variants
        .iter()
        .find(|variant| variant.preset == Some(preset))
        .or_else(|| variants.iter().find(|variant| variant.preset.is_none()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(section: &str, key: &str, value: &str) -> ConfigSetting {
        ConfigSetting {
            section: section.to_owned(),
            key: key.to_owned(),
            value: value.to_owned(),
        }
    }

    fn config(variants: Vec<ConfigVariant>) -> NewEmulatorConfig {
        NewEmulatorConfig {
            emulator_id: "eden".to_owned(),
            serial: "0100F2C0115B6000".to_owned(),
            title: "Steady 30".to_owned(),
            notes: String::new(),
            variants,
        }
    }

    #[test]
    fn settings_cannot_break_out_of_their_line() {
        assert!(is_valid_setting(&setting(
            "Renderer",
            "resolution_setup",
            "3"
        )));
        assert!(is_valid_setting(&setting(
            "",
            "video_shader_enable",
            "true"
        )));
        assert!(is_valid_setting(&setting(
            "Renderer",
            r"use_vsync\default",
            "false"
        )));
        assert!(!is_valid_setting(&setting("Renderer", "a", "1\nexec=evil")));
        assert!(!is_valid_setting(&setting("Renderer]", "a", "1")));
        assert!(!is_valid_setting(&setting("Renderer", "a=b", "1")));
        assert!(!is_valid_setting(&setting(
            "",
            "video_driver",
            "vulkan\" x=\"y"
        )));
        assert!(!is_valid_setting(&setting("Renderer", "", "1")));
        assert!(!is_valid_setting(&setting("Renderer", " padded", "1")));
    }

    #[test]
    fn a_config_has_one_variant_per_preset() {
        let any = ConfigVariant {
            preset: None,
            settings: vec![setting("Renderer", "resolution_setup", "2")],
        };
        let deck = ConfigVariant {
            preset: Some(HardwarePreset::SteamDeck),
            settings: vec![setting("Renderer", "resolution_setup", "1")],
        };
        assert!(is_valid_config(&config(vec![any.clone(), deck.clone()])));
        assert!(!is_valid_config(&config(vec![deck.clone(), deck.clone()])));
        assert!(!is_valid_config(&config(Vec::new())));
        assert!(!is_valid_config(&config(vec![ConfigVariant {
            preset: None,
            settings: Vec::new(),
        }])));
    }

    #[test]
    fn the_matching_preset_wins_over_the_general_variant() {
        let any = ConfigVariant {
            preset: None,
            settings: vec![setting("Renderer", "resolution_setup", "2")],
        };
        let deck = ConfigVariant {
            preset: Some(HardwarePreset::SteamDeck),
            settings: vec![setting("Renderer", "resolution_setup", "1")],
        };
        let variants = vec![any.clone(), deck.clone()];
        assert_eq!(
            pick_variant(&variants, HardwarePreset::SteamDeck),
            Some(&deck)
        );
        assert_eq!(pick_variant(&variants, HardwarePreset::HighEnd), Some(&any));
        assert_eq!(pick_variant(&[deck], HardwarePreset::LowEnd), None);
    }

    #[test]
    fn identifiers_are_checked() {
        assert!(is_valid_emulator_version("v2.3.412"));
        assert!(is_valid_emulator_version("1.2.0+rc1"));
        assert!(!is_valid_emulator_version("1.0/../x"));
        assert!(is_valid_serial("SLUS-20312"));
        assert!(!is_valid_serial("../etc"));
        assert!(is_valid_blake3(&"a".repeat(64)));
        assert!(!is_valid_blake3(&"A".repeat(64)));
        assert!(is_valid_gpu_driver("amdgpu"));
        assert!(!is_valid_gpu_driver("AMD GPU"));
    }
}
