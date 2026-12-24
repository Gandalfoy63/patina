//! Platforms, their emulators and their file formats.
//!
//! This table is data, not logic: a new platform is a new row in
//! [`PLATFORMS`]. Emulator ids refer to the registry in `crates/emulators`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Platform {
    Pc,
    Switch,
    N3ds,
    WiiU,
    GameCube,
    Wii,
    Nds,
    N64,
    Nes,
    Snes,
    Gb,
    Gbc,
    Gba,
    Ps1,
    Ps2,
    Ps3,
    Ps4,
    Psp,
    Xbox360,
    Genesis,
    Saturn,
    Dreamcast,
    Ps5,
    XboxSeries,
}

/// Everything Patina knows about a platform.
#[derive(Debug, Clone, Copy)]
pub struct PlatformInfo {
    pub platform: Platform,
    /// Folder name in the library layout: `<library>/<folder>/<format>/<game>`.
    pub folder: &'static str,
    pub name: &'static str,
    pub short_name: &'static str,
    /// Emulator ids, the first one is the default.
    pub emulators: &'static [&'static str],
    /// File extensions, lowercase, without the dot.
    pub formats: &'static [&'static str],
    /// Shown in Discover with store links only.
    pub is_emulated: bool,
    pub is_playable: bool,
}

pub const PLATFORMS: &[PlatformInfo] = &[
    PlatformInfo {
        platform: Platform::Pc,
        folder: "pc",
        name: "PC",
        short_name: "PC",
        emulators: &[],
        formats: &["exe"],
        is_emulated: false,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Switch,
        folder: "switch",
        name: "Nintendo Switch",
        short_name: "Switch",
        emulators: &["eden", "ryubing", "citron"],
        formats: &["nsp", "xci", "nsz", "xcz"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::N3ds,
        folder: "3ds",
        name: "Nintendo 3DS",
        short_name: "3DS",
        emulators: &["azahar", "retroarch_citra"],
        formats: &["3ds", "cci", "cia"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::WiiU,
        folder: "wiiu",
        name: "Wii U",
        short_name: "Wii U",
        emulators: &["cemu"],
        formats: &["wua", "wud", "wux", "rpx"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::GameCube,
        folder: "gamecube",
        name: "Nintendo GameCube",
        short_name: "GameCube",
        emulators: &["dolphin", "retroarch_dolphin"],
        formats: &["iso", "rvz", "gcz"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Wii,
        folder: "wii",
        name: "Wii",
        short_name: "Wii",
        emulators: &["dolphin", "retroarch_dolphin"],
        formats: &["iso", "rvz", "gcz", "wbfs"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Nds,
        folder: "nds",
        name: "Nintendo DS",
        short_name: "DS",
        emulators: &["melonds", "desmume", "retroarch"],
        formats: &["nds"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::N64,
        folder: "n64",
        name: "Nintendo 64",
        short_name: "N64",
        emulators: &["retroarch", "simple64"],
        formats: &["z64", "n64", "v64"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Nes,
        folder: "nes",
        name: "Nintendo Entertainment System",
        short_name: "NES",
        emulators: &["retroarch"],
        formats: &["nes"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Snes,
        folder: "snes",
        name: "Super Nintendo",
        short_name: "SNES",
        emulators: &["retroarch"],
        formats: &["sfc", "smc"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Gb,
        folder: "gb",
        name: "Game Boy",
        short_name: "GB",
        emulators: &["retroarch", "mgba"],
        formats: &["gb"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Gbc,
        folder: "gbc",
        name: "Game Boy Color",
        short_name: "GBC",
        emulators: &["retroarch", "mgba"],
        formats: &["gbc"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Gba,
        folder: "gba",
        name: "Game Boy Advance",
        short_name: "GBA",
        emulators: &["retroarch", "mgba"],
        formats: &["gba"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Ps1,
        folder: "ps1",
        name: "PlayStation",
        short_name: "PS1",
        emulators: &["duckstation", "retroarch"],
        formats: &["cue", "bin", "chd", "pbp"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Ps2,
        folder: "ps2",
        name: "PlayStation 2",
        short_name: "PS2",
        emulators: &["pcsx2"],
        formats: &["iso", "chd", "cso"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Ps3,
        folder: "ps3",
        name: "PlayStation 3",
        short_name: "PS3",
        emulators: &["rpcs3"],
        // `folder`: a disc or title as copied from the console, started from
        // its `EBOOT.BIN`.
        formats: &["iso", "pkg", "folder"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Ps4,
        folder: "ps4",
        name: "PlayStation 4",
        short_name: "PS4",
        emulators: &["shadps4"],
        formats: &["pkg"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Psp,
        folder: "psp",
        name: "PlayStation Portable",
        short_name: "PSP",
        emulators: &["ppsspp"],
        formats: &["iso", "cso", "chd"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Xbox360,
        folder: "xbox360",
        name: "Xbox 360",
        short_name: "X360",
        emulators: &["xenia_canary"],
        formats: &["iso", "xex"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Genesis,
        folder: "genesis",
        name: "Sega Genesis",
        short_name: "Genesis",
        emulators: &["retroarch"],
        formats: &["md", "bin", "gen"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Saturn,
        folder: "saturn",
        name: "Sega Saturn",
        short_name: "Saturn",
        emulators: &["retroarch_beetle_saturn"],
        formats: &["cue", "chd"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Dreamcast,
        folder: "dreamcast",
        name: "Sega Dreamcast",
        short_name: "Dreamcast",
        emulators: &["flycast", "retroarch_flycast"],
        formats: &["gdi", "chd", "cue"],
        is_emulated: true,
        is_playable: true,
    },
    PlatformInfo {
        platform: Platform::Ps5,
        folder: "ps5",
        name: "PlayStation 5",
        short_name: "PS5",
        emulators: &[],
        formats: &[],
        is_emulated: true,
        is_playable: false,
    },
    PlatformInfo {
        platform: Platform::XboxSeries,
        folder: "xbox_series",
        name: "Xbox Series",
        short_name: "Xbox Series",
        emulators: &[],
        formats: &[],
        is_emulated: true,
        is_playable: false,
    },
];

impl Platform {
    pub fn info(self) -> &'static PlatformInfo {
        PLATFORMS
            .iter()
            .find(|info| info.platform == self)
            .expect("every Platform variant has a row in PLATFORMS")
    }

    pub fn from_folder(folder: &str) -> Option<Self> {
        PLATFORMS
            .iter()
            .find(|info| info.folder == folder)
            .map(|info| info.platform)
    }

    /// Platforms a file extension can belong to. `iso` and `chd` are shared
    /// by several platforms; the caller narrows them by content or hash.
    pub fn candidates_for_extension(extension: &str) -> Vec<Self> {
        let extension = extension.to_ascii_lowercase();
        PLATFORMS
            .iter()
            .filter(|info| info.is_emulated && info.formats.contains(&extension.as_str()))
            .map(|info| info.platform)
            .collect()
    }
}

/// Copies of the same game from different stores share this key, and
/// launchers and the Depot name a game by it: `pc:hades ii early access`.
///
/// Case, punctuation, trademark signs and spacing are ignored:
/// `"DOOM™ Eternal"` and `"Doom Eternal"` on PC are one game.
pub fn merge_key(title: &str, platform: Platform) -> String {
    let words: Vec<String> = title
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    format!("{}:{}", platform.info().folder, words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_key_ignores_case_punctuation_and_trademarks() {
        assert_eq!(
            merge_key("DOOM™ Eternal", Platform::Pc),
            merge_key("Doom  Eternal", Platform::Pc)
        );
        assert_eq!(
            merge_key("Hades II: Early Access", Platform::Pc),
            "pc:hades ii early access"
        );
        assert_ne!(
            merge_key("Tetris", Platform::Gb),
            merge_key("Tetris", Platform::Nes)
        );
    }

    #[test]
    fn every_platform_has_exactly_one_row() {
        let all = [
            Platform::Pc,
            Platform::Switch,
            Platform::N3ds,
            Platform::WiiU,
            Platform::GameCube,
            Platform::Wii,
            Platform::Nds,
            Platform::N64,
            Platform::Nes,
            Platform::Snes,
            Platform::Gb,
            Platform::Gbc,
            Platform::Gba,
            Platform::Ps1,
            Platform::Ps2,
            Platform::Ps3,
            Platform::Ps4,
            Platform::Psp,
            Platform::Xbox360,
            Platform::Genesis,
            Platform::Saturn,
            Platform::Dreamcast,
            Platform::Ps5,
            Platform::XboxSeries,
        ];
        assert_eq!(all.len(), PLATFORMS.len());
        for platform in all {
            let rows = PLATFORMS
                .iter()
                .filter(|info| info.platform == platform)
                .count();
            assert_eq!(rows, 1, "{platform:?}");
        }
    }

    #[test]
    fn folders_are_unique_and_round_trip() {
        for info in PLATFORMS {
            assert_eq!(Platform::from_folder(info.folder), Some(info.platform));
        }
    }

    #[test]
    fn unique_extensions_map_to_one_platform() {
        assert_eq!(
            Platform::candidates_for_extension("NSP"),
            vec![Platform::Switch]
        );
        assert_eq!(
            Platform::candidates_for_extension("gba"),
            vec![Platform::Gba]
        );
        assert_eq!(
            Platform::candidates_for_extension("rvz"),
            vec![Platform::GameCube, Platform::Wii]
        );
    }

    #[test]
    fn iso_is_ambiguous() {
        let candidates = Platform::candidates_for_extension("iso");
        assert!(candidates.contains(&Platform::Ps2));
        assert!(candidates.contains(&Platform::GameCube));
        assert!(candidates.len() > 2);
    }

    #[test]
    fn platforms_without_emulator_are_not_playable() {
        assert!(!Platform::Ps5.info().is_playable);
        assert!(Platform::Ps5.info().emulators.is_empty());
    }
}
