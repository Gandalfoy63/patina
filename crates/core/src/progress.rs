//! What a launcher tells the Depot about a person's progress, for
//! leaderboards, challenges and recaps: store-tracked achievements,
//! RetroAchievements points and games beaten. Self-reported achievements
//! never leave the launcher. See the progress section of
//! `docs/provider-api.md`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::feed::PersonRef;
use crate::social::{PresenceGame, is_valid_game, is_valid_text};

pub const MAX_REPORTED_GAMES: usize = 1000;
pub const MAX_REPORTED_ACHIEVEMENTS: usize = 2000;
const MAX_API_NAME_CHARACTERS: usize = 200;
const MAX_ACHIEVEMENT_TITLE_CHARACTERS: usize = 200;
/// More points than any RetroAchievements set gives for one achievement.
const MAX_ACHIEVEMENT_POINTS: i64 = 1000;
pub const LEADERBOARD_SIZE: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AchievementSource {
    Steam,
    Retroachievements,
}

impl AchievementSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Steam => "steam",
            Self::Retroachievements => "retroachievements",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "steam" => Some(Self::Steam),
            "retroachievements" => Some(Self::Retroachievements),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UnlockedAchievement {
    pub source: AchievementSource,
    pub api_name: String,
    pub title: String,
    #[ts(type = "number")]
    pub unlocked_at: i64,
    /// RetroAchievements points.
    #[ts(type = "number | null")]
    pub points: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameProgress {
    pub game: PresenceGame,
    pub achievements_total: u32,
    pub unlocked: Vec<UnlockedAchievement>,
    #[ts(type = "number | null")]
    pub beaten_at: Option<i64>,
}

/// `PUT /social/progress`: merged into what the Depot knows, never removing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProgressReport {
    pub games: Vec<GameProgress>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LeaderboardMetric {
    /// Minutes the Depot saw through presence.
    Playtime,
    Achievements,
    RetroPoints,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LeaderboardPeriod {
    Week,
    Month,
    All,
}

impl LeaderboardPeriod {
    /// The first second counted, or `None` for all time.
    pub fn since(self, now: i64) -> Option<i64> {
        const DAY: i64 = 24 * 60 * 60;
        match self {
            Self::Week => Some(now - 7 * DAY),
            Self::Month => Some(now - 30 * DAY),
            Self::All => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeaderboardEntry {
    pub rank: u32,
    pub person: PersonRef,
    #[ts(type = "number")]
    pub value: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Leaderboard {
    pub metric: LeaderboardMetric,
    pub period: LeaderboardPeriod,
    /// Best first; equal values share a rank. Only people whose stats the
    /// viewer may see.
    pub entries: Vec<LeaderboardEntry>,
}

pub fn is_valid_achievement(achievement: &UnlockedAchievement) -> bool {
    !achievement.api_name.is_empty()
        && is_valid_text(&achievement.api_name, MAX_API_NAME_CHARACTERS, false)
        && is_valid_text(&achievement.title, MAX_ACHIEVEMENT_TITLE_CHARACTERS, false)
        && achievement.unlocked_at > 0
        && achievement
            .points
            .is_none_or(|points| (0..=MAX_ACHIEVEMENT_POINTS).contains(&points))
}

pub fn is_valid_report(report: &ProgressReport) -> bool {
    report.games.len() <= MAX_REPORTED_GAMES
        && report.games.iter().all(|progress| {
            is_valid_game(&progress.game)
                && progress.unlocked.len() <= MAX_REPORTED_ACHIEVEMENTS
                && progress.unlocked.len() <= progress.achievements_total as usize
                && progress.unlocked.iter().all(is_valid_achievement)
                && progress.beaten_at.is_none_or(|at| at > 0)
        })
}

/// The most a launcher sends in one report, under the Depot's JSON limit.
pub const MAX_REPORT_BYTES: usize = 48 * 1024;
/// Brackets, a key and commas around the games list.
const REPORT_OVERHEAD_BYTES: usize = 32;

fn json_len<T: Serialize>(value: &T) -> usize {
    // Plain data with string keys always serializes.
    serde_json::to_vec(value).map_or(0, |bytes| bytes.len()) + 1
}

/// Splits progress into reports of at most `max_bytes` each, splitting one
/// game's unlocks across reports when they do not fit in one. The Depot
/// merges reports, so the pieces add up.
pub fn split_report(games: Vec<GameProgress>, max_bytes: usize) -> Vec<ProgressReport> {
    let mut reports = Vec::new();
    let mut current: Vec<GameProgress> = Vec::new();
    let mut current_size = REPORT_OVERHEAD_BYTES;
    for mut game in games {
        let unlocked = std::mem::take(&mut game.unlocked);
        let base_size = json_len(&game);
        let mut pieces: Vec<(Vec<UnlockedAchievement>, usize)> = vec![(Vec::new(), base_size)];
        for achievement in unlocked {
            let size = json_len(&achievement);
            let Some(piece) = pieces.last_mut() else {
                break;
            };
            if piece.1 + size + REPORT_OVERHEAD_BYTES > max_bytes && !piece.0.is_empty() {
                pieces.push((vec![achievement], base_size + size));
            } else {
                piece.0.push(achievement);
                piece.1 += size;
            }
        }
        for (unlocked, size) in pieces {
            if current_size + size > max_bytes && !current.is_empty() {
                reports.push(ProgressReport {
                    games: std::mem::take(&mut current),
                });
                current_size = REPORT_OVERHEAD_BYTES;
            }
            current.push(GameProgress {
                unlocked,
                ..game.clone()
            });
            current_size += size;
        }
    }
    if !current.is_empty() {
        reports.push(ProgressReport { games: current });
    }
    reports
}

/// Ranks sorted values, best first: equal values share a rank (1, 2, 2, 4).
pub fn rank(mut values: Vec<(PersonRef, i64)>) -> Vec<LeaderboardEntry> {
    values.sort_by(|first, second| {
        second.1.cmp(&first.1).then_with(|| {
            first
                .0
                .display_name
                .to_lowercase()
                .cmp(&second.0.display_name.to_lowercase())
        })
    });
    let mut entries: Vec<LeaderboardEntry> = Vec::with_capacity(values.len());
    for (index, (person, value)) in values.into_iter().enumerate() {
        let rank = match entries.last() {
            Some(previous) if previous.value == value => previous.rank,
            _ => u32::try_from(index + 1).unwrap_or(u32::MAX),
        };
        entries.push(LeaderboardEntry {
            rank,
            person,
            value,
        });
    }
    entries.truncate(LEADERBOARD_SIZE);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: i64, name: &str) -> PersonRef {
        PersonRef {
            id,
            display_name: name.to_owned(),
        }
    }

    #[test]
    fn big_progress_splits_under_the_limit_and_adds_up() {
        let game = |index: usize, unlocks: usize| GameProgress {
            game: PresenceGame {
                game_key: format!("pc:game {index}"),
                title: format!("Game {index}"),
                platform: "pc".to_owned(),
            },
            achievements_total: 5000,
            unlocked: (0..unlocks)
                .map(|number| UnlockedAchievement {
                    source: AchievementSource::Steam,
                    api_name: format!("ACHIEVEMENT_{number:04}"),
                    title: format!("A long achievement title number {number}"),
                    unlocked_at: 1_700_000_000,
                    points: None,
                })
                .collect(),
            beaten_at: None,
        };
        let games: Vec<GameProgress> = (0..300).map(|index| game(index, index % 7)).collect();
        let mut all = games.clone();
        all.push(game(999, 3000));
        let reports = split_report(all, MAX_REPORT_BYTES);
        assert!(reports.len() > 1);
        for report in &reports {
            assert!(serde_json::to_vec(report).unwrap().len() <= MAX_REPORT_BYTES);
        }
        let unlocks: usize = reports
            .iter()
            .flat_map(|report| &report.games)
            .map(|game| game.unlocked.len())
            .sum();
        let expected: usize = games.iter().map(|game| game.unlocked.len()).sum::<usize>() + 3000;
        assert_eq!(unlocks, expected);
        assert!(split_report(Vec::new(), MAX_REPORT_BYTES).is_empty());
    }

    #[test]
    fn equal_values_share_a_rank() {
        let entries = rank(vec![
            (person(1, "Sam"), 10),
            (person(2, "Alex"), 30),
            (person(3, "Kim"), 10),
            (person(4, "Lou"), 5),
        ]);
        let ranks: Vec<(u32, i64)> = entries
            .iter()
            .map(|entry| (entry.rank, entry.value))
            .collect();
        assert_eq!(ranks, vec![(1, 30), (2, 10), (2, 10), (4, 5)]);
        assert_eq!(entries[1].person.display_name, "Kim", "ties by name");
    }

    #[test]
    fn reports_cannot_claim_more_unlocks_than_achievements() {
        let unlocked = UnlockedAchievement {
            source: AchievementSource::Retroachievements,
            api_name: "1234".to_owned(),
            title: "Bomb the base".to_owned(),
            unlocked_at: 1_700_000_000,
            points: Some(10),
        };
        let progress = |total, points| ProgressReport {
            games: vec![GameProgress {
                game: PresenceGame {
                    game_key: "snes:super metroid".to_owned(),
                    title: "Super Metroid".to_owned(),
                    platform: "snes".to_owned(),
                },
                achievements_total: total,
                unlocked: vec![UnlockedAchievement {
                    points,
                    ..unlocked.clone()
                }],
                beaten_at: None,
            }],
        };
        assert!(is_valid_report(&progress(64, Some(10))));
        assert!(!is_valid_report(&progress(0, Some(10))));
        assert!(!is_valid_report(&progress(64, Some(5000))));
    }
}
