//! Save states sent to a friend through the Depot (section 8.16). A state
//! is tied to the game, the ROM it was made with and the emulator version;
//! the receiving launcher warns when its own differ.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::emulator_data::{is_valid_emulator_id, is_valid_emulator_version};
use crate::feed::PersonRef;
use crate::saves::is_valid_game_key;

pub const MAX_TITLE_CHARS: usize = 120;
pub const MAX_NOTE_CHARS: usize = 200;
/// States waiting for one person; the oldest must be taken or removed first.
pub const MAX_WAITING_PER_RECIPIENT: i64 = 100;

/// `POST /api/v1/save-states` query: who gets it and what it was made with.
/// The body is the state file; `X-Patina-BLAKE3` holds its checksum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SaveStateUpload {
    #[ts(type = "number")]
    pub recipient_id: i64,
    pub game_key: String,
    pub title: String,
    /// CRC-32 of the ROM the state was made with, 8 lowercase hex digits.
    pub rom_crc32: String,
    pub emulator_id: String,
    pub emulator_version: String,
    #[serde(default)]
    pub note: String,
}

pub fn is_valid_crc32(text: &str) -> bool {
    text.len() == 8
        && text
            .chars()
            .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character))
}

impl SaveStateUpload {
    /// Why the upload is refused, or `None`.
    pub fn problem(&self) -> Option<&'static str> {
        if !is_valid_game_key(&self.game_key) {
            return Some("The game is not valid.");
        }
        let title = self.title.trim();
        if title.is_empty() || title.chars().count() > MAX_TITLE_CHARS {
            return Some("The title is empty or too long.");
        }
        if !is_valid_crc32(&self.rom_crc32) {
            return Some("The game file checksum is not valid.");
        }
        if !is_valid_emulator_id(&self.emulator_id)
            || !is_valid_emulator_version(&self.emulator_version)
        {
            return Some("The emulator is not valid.");
        }
        if self.note.chars().count() > MAX_NOTE_CHARS || self.note.chars().any(char::is_control) {
            return Some("The note is too long.");
        }
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SharedSaveState {
    #[ts(type = "number")]
    pub id: i64,
    pub sender: PersonRef,
    pub recipient: PersonRef,
    /// Sent by the person asking.
    pub is_sent_by_me: bool,
    pub game_key: String,
    pub title: String,
    pub rom_crc32: String,
    pub emulator_id: String,
    pub emulator_version: String,
    pub note: String,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub blake3: String,
    #[ts(type = "number")]
    pub created_at: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upload() -> SaveStateUpload {
        SaveStateUpload {
            recipient_id: 2,
            game_key: "snes:chrono trigger".to_owned(),
            title: "Chrono Trigger".to_owned(),
            rom_crc32: "2d206bf7".to_owned(),
            emulator_id: "retroarch".to_owned(),
            emulator_version: "1.22.2".to_owned(),
            note: "Right before Lavos".to_owned(),
        }
    }

    #[test]
    fn uploads_are_checked() {
        assert_eq!(upload().problem(), None);
        let mut bad = upload();
        bad.rom_crc32 = "2D206BF7".to_owned();
        assert!(bad.problem().is_some());
        let mut bad = upload();
        bad.note = "x".repeat(MAX_NOTE_CHARS + 1);
        assert!(bad.problem().is_some());
        let mut bad = upload();
        bad.game_key = "../etc".to_owned();
        assert!(bad.problem().is_some());
    }
}
