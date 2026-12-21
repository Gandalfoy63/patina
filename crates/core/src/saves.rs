//! Save snapshots kept on the Depot for each person, so their saves follow
//! them between computers. See the saves section of `docs/provider-api.md`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The archive's SHA-256, hex, sent with an upload and a download.
pub const SAVE_CHECKSUM_HEADER: &str = "x-patina-sha256";
/// Largest snapshot the Depot accepts.
pub const MAX_SAVE_SNAPSHOT_BYTES: u64 = 1024 * 1024 * 1024;
/// Snapshots the Depot keeps per person and game; older ones are removed.
pub const SAVE_SNAPSHOTS_KEPT: i64 = 20;
const MAX_GAME_KEY_CHARACTERS: usize = 200;
const MAX_DEVICE_NAME_CHARACTERS: usize = 100;

/// One snapshot of a game's saves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SaveSnapshot {
    pub id: String,
    /// The game across computers and stores: `pc:hollow knight`.
    pub game_key: String,
    /// Unix seconds.
    pub created_at: i64,
    /// The newest save file's modified time, Unix seconds.
    pub saved_at: i64,
    pub device_name: String,
    pub playtime_minutes: i64,
    pub file_count: i64,
    pub size_bytes: i64,
    pub checksum: String,
}

/// What a launcher says about the snapshot it uploads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadSaveQuery {
    pub game_key: String,
    pub saved_at: i64,
    pub device_name: String,
    pub playtime_minutes: i64,
    pub file_count: i64,
}

/// A platform folder name, a colon, then lowercase words.
pub fn is_valid_game_key(key: &str) -> bool {
    let Some((platform, title)) = key.split_once(':') else {
        return false;
    };
    let is_platform = !platform.is_empty()
        && platform.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        });
    let is_title = !title.trim().is_empty()
        && title.chars().all(|character| {
            (character.is_alphanumeric() && !character.is_uppercase()) || character == ' '
        });
    is_platform && is_title && key.chars().count() <= MAX_GAME_KEY_CHARACTERS
}

pub fn is_valid_device_name(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty()
        && trimmed.chars().count() <= MAX_DEVICE_NAME_CHARACTERS
        && !trimmed.chars().any(char::is_control)
}

pub fn is_valid_checksum(checksum: &str) -> bool {
    checksum.len() == 64
        && checksum
            .chars()
            .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_game_keys() {
        assert!(is_valid_game_key("pc:hollow knight"));
        assert!(is_valid_game_key("ps2:okami"));
        assert!(is_valid_game_key("pc:pokémon 2"));
        assert!(!is_valid_game_key("pc:Hollow Knight"));
        assert!(!is_valid_game_key("pc:../../etc"));
        assert!(!is_valid_game_key("hollow knight"));
        assert!(!is_valid_game_key("pc: "));
    }

    #[test]
    fn checks_device_names_and_checksums() {
        assert!(is_valid_device_name("Steam Deck"));
        assert!(!is_valid_device_name(" "));
        assert!(!is_valid_device_name("bad\nname"));
        assert!(is_valid_checksum(&"a".repeat(64)));
        assert!(!is_valid_checksum(&"A".repeat(64)));
        assert!(!is_valid_checksum("abc"));
    }
}
