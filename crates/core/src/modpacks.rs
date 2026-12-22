//! Modpacks: a mod profile shared on the Depot. A modpack lists mods by
//! their source (mod.io or Nexus Mods), in load order, with the game's
//! config files it changes. The Depot never stores mod files: each person
//! downloads them from the source with their own account.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::feed::PersonRef;
use crate::social::{PresenceGame, is_valid_game, is_valid_text};

pub const MAX_MODPACK_NAME_CHARACTERS: usize = 80;
pub const MAX_MODPACK_DESCRIPTION_CHARACTERS: usize = 4000;
pub const MAX_GAME_VERSION_CHARACTERS: usize = 40;
pub const MAX_MODPACK_MODS: usize = 500;
pub const MAX_MOD_NAME_CHARACTERS: usize = 200;
/// mod.io ids, Nexus domains and file ids are short.
pub const MAX_SOURCE_ID_CHARACTERS: usize = 64;
pub const MAX_CONFIG_FILES: usize = 50;
pub const MAX_CONFIG_PATH_CHARACTERS: usize = 260;
pub const MAX_CONFIG_FILE_BYTES: usize = 256 * 1024;
pub const MAX_CONFIG_TOTAL_BYTES: usize = 2 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ModSource {
    Modio,
    Nexus,
}

/// One mod of a modpack, by its source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModpackMod {
    pub source: ModSource,
    /// The game on the source: a mod.io game id or a Nexus domain.
    pub source_game: String,
    pub mod_id: String,
    /// The exact file the author used, when the source names one.
    pub file_id: Option<String>,
    pub name: String,
    pub version: Option<String>,
    pub is_enabled: bool,
}

/// A text file the modpack puts in the game folder, such as an ini.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModpackConfigFile {
    /// Relative to the game folder, with `/` separators.
    pub path: String,
    pub content: String,
}

/// What a person publishes, or republishes over their own modpack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewModpack {
    pub game: PresenceGame,
    pub name: String,
    pub description: String,
    pub game_version: Option<String>,
    /// In load order: later mods win.
    pub mods: Vec<ModpackMod>,
    pub config_files: Vec<ModpackConfigFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModpackSummary {
    #[ts(type = "number")]
    pub id: i64,
    pub game: PresenceGame,
    pub name: String,
    pub description: String,
    pub game_version: Option<String>,
    pub author: PersonRef,
    pub mod_count: u32,
    pub positive: u32,
    pub negative: u32,
    /// The viewer's own rating.
    pub my_rating: Option<bool>,
    pub comment_count: u32,
    #[ts(type = "number")]
    pub updated_at: i64,
    /// The viewer wrote it.
    pub is_mine: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Modpack {
    pub summary: ModpackSummary,
    pub mods: Vec<ModpackMod>,
    pub config_files: Vec<ModpackConfigFile>,
}

/// A thumbs up or down; `None` takes the viewer's rating back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModpackRating {
    pub is_positive: Option<bool>,
}

fn is_valid_source_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_SOURCE_ID_CHARACTERS
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
}

/// A path that stays inside the game folder.
pub fn is_valid_config_path(path: &str) -> bool {
    !path.is_empty()
        && path.chars().count() <= MAX_CONFIG_PATH_CHARACTERS
        && !path.starts_with('/')
        && path.split('/').all(|part| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
                && !part.chars().any(char::is_control)
        })
}

fn is_valid_mod(entry: &ModpackMod) -> bool {
    let is_source_game = match entry.source {
        ModSource::Modio => {
            !entry.source_game.is_empty()
                && entry
                    .source_game
                    .chars()
                    .all(|character| character.is_ascii_digit())
        }
        ModSource::Nexus => is_valid_source_id(&entry.source_game),
    };
    is_source_game
        && entry.source_game.len() <= MAX_SOURCE_ID_CHARACTERS
        && is_valid_source_id(&entry.mod_id)
        && entry.file_id.as_deref().is_none_or(is_valid_source_id)
        && !entry.name.trim().is_empty()
        && is_valid_text(&entry.name, MAX_MOD_NAME_CHARACTERS, false)
        && entry
            .version
            .as_deref()
            .is_none_or(|version| is_valid_text(version, MAX_GAME_VERSION_CHARACTERS, false))
}

fn is_valid_config_file(file: &ModpackConfigFile) -> bool {
    is_valid_config_path(&file.path)
        && file.content.len() <= MAX_CONFIG_FILE_BYTES
        && !file
            .content
            .chars()
            .any(|character| character.is_control() && !matches!(character, '\n' | '\r' | '\t'))
}

pub fn is_valid_modpack(modpack: &NewModpack) -> bool {
    let total_config_bytes: usize = modpack
        .config_files
        .iter()
        .map(|file| file.content.len())
        .sum();
    let mut paths: Vec<String> = modpack
        .config_files
        .iter()
        .map(|file| file.path.to_lowercase())
        .collect();
    paths.sort();
    let has_duplicate_path = paths.windows(2).any(|pair| pair[0] == pair[1]);
    is_valid_game(&modpack.game)
        && !modpack.name.trim().is_empty()
        && is_valid_text(&modpack.name, MAX_MODPACK_NAME_CHARACTERS, false)
        && is_valid_text(
            &modpack.description,
            MAX_MODPACK_DESCRIPTION_CHARACTERS,
            true,
        )
        && modpack
            .game_version
            .as_deref()
            .is_none_or(|version| is_valid_text(version, MAX_GAME_VERSION_CHARACTERS, false))
        && !modpack.mods.is_empty()
        && modpack.mods.len() <= MAX_MODPACK_MODS
        && modpack.mods.iter().all(is_valid_mod)
        && modpack.config_files.len() <= MAX_CONFIG_FILES
        && modpack.config_files.iter().all(is_valid_config_file)
        && total_config_bytes <= MAX_CONFIG_TOTAL_BYTES
        && !has_duplicate_path
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modpack() -> NewModpack {
        NewModpack {
            game: PresenceGame {
                game_key: "pc:skyrim special edition".to_owned(),
                title: "Skyrim Special Edition".to_owned(),
                platform: "pc".to_owned(),
            },
            name: "Survival".to_owned(),
            description: "Harder winters.\nMore food.".to_owned(),
            game_version: Some("1.6.1170".to_owned()),
            mods: vec![
                ModpackMod {
                    source: ModSource::Nexus,
                    source_game: "skyrimspecialedition".to_owned(),
                    mod_id: "266".to_owned(),
                    file_id: Some("1000172397".to_owned()),
                    name: "Frostfall".to_owned(),
                    version: Some("3.4.1".to_owned()),
                    is_enabled: true,
                },
                ModpackMod {
                    source: ModSource::Modio,
                    source_game: "1".to_owned(),
                    mod_id: "2".to_owned(),
                    file_id: None,
                    name: "HD Pack".to_owned(),
                    version: None,
                    is_enabled: false,
                },
            ],
            config_files: vec![ModpackConfigFile {
                path: "Data/SKSE/Plugins/frostfall.ini".to_owned(),
                content: "[General]\r\nbHarder=1\n".to_owned(),
            }],
        }
    }

    #[test]
    fn a_full_modpack_is_valid() {
        assert!(is_valid_modpack(&modpack()));
    }

    #[test]
    fn config_files_stay_inside_the_game_folder() {
        for path in [
            "../x.ini",
            "/etc/x",
            "a/../../x",
            "C:/x.ini",
            "a\\b.ini",
            "",
        ] {
            let mut pack = modpack();
            pack.config_files[0].path = path.to_owned();
            assert!(!is_valid_modpack(&pack), "{path}");
        }
        let mut pack = modpack();
        pack.config_files.push(pack.config_files[0].clone());
        assert!(!is_valid_modpack(&pack), "duplicate path");
        let mut pack = modpack();
        pack.config_files[0].content = "x".repeat(MAX_CONFIG_FILE_BYTES + 1);
        assert!(!is_valid_modpack(&pack));
    }

    #[test]
    fn mods_name_their_source_plainly() {
        let mut pack = modpack();
        pack.mods[1].source_game = "skyrim".to_owned();
        assert!(!is_valid_modpack(&pack), "mod.io games are numbers");
        let mut pack = modpack();
        pack.mods[0].mod_id = "266/../1".to_owned();
        assert!(!is_valid_modpack(&pack));
        let mut pack = modpack();
        pack.mods.clear();
        assert!(!is_valid_modpack(&pack));
        let mut pack = modpack();
        pack.name = "  ".to_owned();
        assert!(!is_valid_modpack(&pack));
    }
}
