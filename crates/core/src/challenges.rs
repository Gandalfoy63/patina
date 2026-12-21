//! Challenges: a goal, a window and a result board, set by a group's
//! moderators for the group or by the Depot owner for everyone. Results
//! come from the progress launchers report and the play the Depot saw.
//! See the challenges section of `docs/provider-api.md`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::feed::{PersonRef, is_valid_writing};
use crate::progress::LeaderboardEntry;
use crate::social::{PresenceGame, is_valid_game, is_valid_text};

pub const MAX_CHALLENGE_TITLE_CHARACTERS: usize = 100;
pub const MAX_CHALLENGE_DAYS: i64 = 90;
/// Challenges running or planned at once, per group and Depot-wide.
pub const MAX_OPEN_CHALLENGES: i64 = 20;
/// Ended challenges stay listed this long.
pub const ENDED_CHALLENGE_DAYS: i64 = 14;
const MAX_API_NAME_CHARACTERS: usize = 200;
const SECONDS_PER_DAY: i64 = 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ChallengeGoal {
    /// Beat the game inside the window; the earliest ranks first.
    BeatGame { game: PresenceGame },
    /// Play the most inside the window, one game or any.
    MostPlaytime { game: Option<PresenceGame> },
    /// Unlock this store-tracked achievement inside the window; the earliest ranks first.
    UnlockAchievement {
        game: PresenceGame,
        api_name: String,
        title: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Challenge {
    #[ts(type = "number")]
    pub id: i64,
    /// Empty for a Depot-wide challenge from the owner.
    #[ts(type = "number | null")]
    pub group_id: Option<i64>,
    pub group_name: Option<String>,
    pub title: String,
    pub goal: ChallengeGoal,
    #[ts(type = "number")]
    pub starts_at: i64,
    #[ts(type = "number")]
    pub ends_at: i64,
    /// Empty for the owner's challenges.
    pub created_by: Option<PersonRef>,
    /// For playtime, minutes, most first; for the other goals, the Unix
    /// second each person got there, earliest first. People whose stats are
    /// hidden from the viewer are left out.
    pub results: Vec<LeaderboardEntry>,
    pub can_delete: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewChallenge {
    pub title: String,
    pub goal: ChallengeGoal,
    #[ts(type = "number")]
    pub starts_at: i64,
    #[ts(type = "number")]
    pub ends_at: i64,
}

/// The owner's view in the admin UI: no results, which belong to players.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotChallenge {
    #[ts(type = "number")]
    pub id: i64,
    pub title: String,
    pub goal: ChallengeGoal,
    #[ts(type = "number")]
    pub starts_at: i64,
    #[ts(type = "number")]
    pub ends_at: i64,
}

fn is_valid_goal(goal: &ChallengeGoal) -> bool {
    match goal {
        ChallengeGoal::BeatGame { game } => is_valid_game(game),
        ChallengeGoal::MostPlaytime { game } => game.as_ref().is_none_or(is_valid_game),
        ChallengeGoal::UnlockAchievement {
            game,
            api_name,
            title,
        } => {
            is_valid_game(game)
                && !api_name.is_empty()
                && is_valid_text(api_name, MAX_API_NAME_CHARACTERS, false)
                && is_valid_writing(title, MAX_CHALLENGE_TITLE_CHARACTERS * 2)
                && !title.contains('\n')
        }
    }
}

/// A challenge ends after it starts, in the future, at most 90 days long.
pub fn is_valid_challenge(challenge: &NewChallenge, now: i64) -> bool {
    is_valid_writing(&challenge.title, MAX_CHALLENGE_TITLE_CHARACTERS)
        && !challenge.title.contains('\n')
        && is_valid_goal(&challenge.goal)
        && challenge.ends_at > challenge.starts_at
        && challenge.ends_at > now
        && challenge.starts_at >= now - SECONDS_PER_DAY
        && challenge.ends_at - challenge.starts_at <= MAX_CHALLENGE_DAYS * SECONDS_PER_DAY
}

#[cfg(test)]
mod tests {
    use super::*;

    fn challenge(starts_at: i64, ends_at: i64) -> NewChallenge {
        NewChallenge {
            title: "Kart week".to_owned(),
            goal: ChallengeGoal::MostPlaytime { game: None },
            starts_at,
            ends_at,
        }
    }

    #[test]
    fn challenges_have_a_sane_window() {
        let now = 1_800_000_000;
        let week = 7 * SECONDS_PER_DAY;
        assert!(is_valid_challenge(&challenge(now, now + week), now));
        assert!(
            !is_valid_challenge(&challenge(now, now), now),
            "empty window"
        );
        assert!(
            !is_valid_challenge(&challenge(now - week, now - 1), now),
            "over"
        );
        assert!(!is_valid_challenge(
            &challenge(now, now + 100 * SECONDS_PER_DAY),
            now
        ));
    }

    #[test]
    fn achievement_goals_name_the_achievement() {
        let now = 1_800_000_000;
        let mut unlock = challenge(now, now + SECONDS_PER_DAY);
        unlock.goal = ChallengeGoal::UnlockAchievement {
            game: PresenceGame {
                game_key: "snes:super metroid".to_owned(),
                title: "Super Metroid".to_owned(),
                platform: "snes".to_owned(),
            },
            api_name: String::new(),
            title: "Bomb the base".to_owned(),
        };
        assert!(!is_valid_challenge(&unlock, now));
    }
}
