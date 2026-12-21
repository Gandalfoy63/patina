//! How well a game runs in an emulator, as people on the Depot report it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::feed::PersonRef;
use crate::social::{PresenceGame, is_valid_game, is_valid_text};

pub const MAX_COMPAT_NOTE_CHARACTERS: usize = 500;
const MAX_EMULATOR_ID_CHARACTERS: usize = 32;

/// From best to worst, in the words emulator compatibility lists use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CompatRating {
    Perfect,
    Playable,
    InGame,
    Menus,
    Broken,
}

impl CompatRating {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Perfect => "perfect",
            Self::Playable => "playable",
            Self::InGame => "in_game",
            Self::Menus => "menus",
            Self::Broken => "broken",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::Perfect,
            Self::Playable,
            Self::InGame,
            Self::Menus,
            Self::Broken,
        ]
        .into_iter()
        .find(|rating| rating.as_str() == text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CompatReport {
    pub author: PersonRef,
    /// An emulator id from Patina's registry: `pcsx2`, `retroarch`.
    pub emulator_id: String,
    pub rating: CompatRating,
    pub note: String,
    #[ts(type = "number")]
    pub updated_at: i64,
}

/// Every report on one game, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameCompatibility {
    /// Other people's reports.
    pub reports: Vec<CompatReport>,
    /// The viewer's own, one per emulator.
    pub mine: Vec<CompatReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CompatReportUpdate {
    pub game: PresenceGame,
    pub emulator_id: String,
    pub rating: CompatRating,
    pub note: String,
}

pub fn is_valid_emulator_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_EMULATOR_ID_CHARACTERS
        && id.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}

pub fn is_valid_report(report: &CompatReportUpdate) -> bool {
    is_valid_game(&report.game)
        && is_valid_emulator_id(&report.emulator_id)
        && is_valid_text(&report.note, MAX_COMPAT_NOTE_CHARACTERS, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(emulator_id: &str, note: &str) -> CompatReportUpdate {
        CompatReportUpdate {
            game: PresenceGame {
                game_key: "ps2:okami".to_owned(),
                title: "Okami".to_owned(),
                platform: "ps2".to_owned(),
            },
            emulator_id: emulator_id.to_owned(),
            rating: CompatRating::Playable,
            note: note.to_owned(),
        }
    }

    #[test]
    fn checks_reports() {
        assert!(is_valid_report(&report("pcsx2", "")));
        assert!(is_valid_report(&report(
            "pcsx2",
            "Fine with\nthe Vulkan renderer"
        )));
        assert!(!is_valid_report(&report("PCSX2", "")));
        assert!(!is_valid_report(&report("../x", "")));
        assert!(!is_valid_report(&report("pcsx2", &"a".repeat(501))));
        assert!(!is_valid_report(&report("pcsx2", "bell\u{7}")));
    }

    #[test]
    fn ratings_round_trip() {
        for rating in [
            CompatRating::Perfect,
            CompatRating::Playable,
            CompatRating::InGame,
            CompatRating::Menus,
            CompatRating::Broken,
        ] {
            assert_eq!(CompatRating::parse(rating.as_str()), Some(rating));
        }
        assert_eq!(
            serde_json::to_string(&CompatRating::InGame).unwrap(),
            "\"in_game\""
        );
    }
}
