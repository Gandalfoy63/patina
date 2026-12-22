//! Patina badges, levels and goals (section 8.14). The launcher works them
//! out from its play history and sends the result to the Depot, which shows
//! it on the profile to whoever may see the person's stats.
//!
//! XP: one point per tracked minute of play, at most `DAILY_PLAY_XP` a day,
//! `BEATEN_XP` per game beaten (at most `DAILY_BEATEN_GAMES` a day), and
//! each badge tier's own points. Sessions with cheats and paused tracking
//! earn nothing.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const DAILY_PLAY_XP: u32 = 240;
pub const BEATEN_XP: u32 = 100;
pub const DAILY_BEATEN_GAMES: u32 = 3;
/// XP between level `n` and `n + 1` grows by this each level.
const LEVEL_STEP_XP: u64 = 100;
pub const MAX_GOALS: usize = 20;
pub const MAX_LEVEL: u32 = 1000;
const MAX_GOAL_TARGET: u32 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum BadgeId {
    /// Games beaten on a console platform.
    RetroBeaten,
    /// Platforms with play recorded by Patina.
    PlatformsPlayed,
    /// Hours played with friends, as the Depot recorded them.
    PlayedTogether,
    /// Games beaten anywhere.
    GamesBeaten,
    /// Hours of play Patina recorded.
    HoursPlayed,
}

impl BadgeId {
    pub const ALL: [Self; 5] = [
        Self::RetroBeaten,
        Self::PlatformsPlayed,
        Self::PlayedTogether,
        Self::GamesBeaten,
        Self::HoursPlayed,
    ];

    /// What each tier asks for, lowest first.
    pub fn tiers(self) -> &'static [u32] {
        match self {
            Self::RetroBeaten => &[1, 10, 25],
            Self::PlatformsPlayed => &[3, 5, 10],
            Self::PlayedTogether => &[10, 50, 100],
            Self::GamesBeaten => &[5, 25, 100],
            Self::HoursPlayed => &[10, 100, 500],
        }
    }

    /// XP a tier gives: 50, 100, 200.
    pub fn tier_xp(tier: u8) -> u32 {
        50 << u32::from(tier.saturating_sub(1).min(2))
    }

    /// The highest tier `value` reaches, 0 for none.
    pub fn tier_for(self, value: u32) -> u8 {
        let reached = self
            .tiers()
            .iter()
            .filter(|&&target| value >= target)
            .count();
        u8::try_from(reached).unwrap_or(u8::MAX)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EarnedBadge {
    pub badge: BadgeId,
    /// 1 to the badge's number of tiers.
    pub tier: u8,
    #[ts(type = "number")]
    pub earned_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GoalKind {
    BeatGames,
    PlayHours,
    /// Games played for the first time.
    PlayNewGames,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GoalProgress {
    pub kind: GoalKind,
    pub target: u32,
    pub progress: u32,
    #[ts(type = "number")]
    pub starts_at: i64,
    #[ts(type = "number")]
    pub ends_at: i64,
}

/// Body of `PUT /api/v1/social/progression`, and what a profile shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProgressionSummary {
    pub level: u32,
    #[ts(type = "number")]
    pub xp: u64,
    pub badges: Vec<EarnedBadge>,
    pub goals: Vec<GoalProgress>,
}

/// Answer of `GET /api/v1/social/progression/together`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TogetherMinutes {
    #[ts(type = "number")]
    pub minutes: i64,
}

/// XP needed to reach `level` from level 1: 0, 100, 300, 600, 1000...
pub fn level_start_xp(level: u32) -> u64 {
    let level = u64::from(level.max(1));
    LEVEL_STEP_XP * level * (level - 1) / 2
}

pub fn level_for_xp(xp: u64) -> u32 {
    let mut level = 1;
    while level < MAX_LEVEL && level_start_xp(level + 1) <= xp {
        level += 1;
    }
    level
}

pub fn is_valid_goal(target: u32, starts_at: i64, ends_at: i64) -> bool {
    (1..=MAX_GOAL_TARGET).contains(&target) && starts_at < ends_at
}

pub fn is_valid_summary(summary: &ProgressionSummary) -> bool {
    let mut seen: Vec<(BadgeId, u8)> = Vec::new();
    let are_badges_valid = summary.badges.iter().all(|earned| {
        let tiers = earned.badge.tiers().len();
        let is_new = !seen.contains(&(earned.badge, earned.tier));
        seen.push((earned.badge, earned.tier));
        is_new && (1..=tiers).contains(&usize::from(earned.tier))
    });
    are_badges_valid
        && summary.badges.len() <= BadgeId::ALL.len() * 3
        && summary.goals.len() <= MAX_GOALS
        && summary
            .goals
            .iter()
            .all(|goal| is_valid_goal(goal.target, goal.starts_at, goal.ends_at))
        && (1..=MAX_LEVEL).contains(&summary.level)
        && summary.level == level_for_xp(summary.xp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_grow_slower_as_they_rise() {
        assert_eq!(level_for_xp(0), 1);
        assert_eq!(level_for_xp(99), 1);
        assert_eq!(level_for_xp(100), 2);
        assert_eq!(level_for_xp(300), 3);
        assert_eq!(level_for_xp(4_500), 10);
        assert_eq!(level_start_xp(10), 4_500);
        assert_eq!(level_for_xp(u64::MAX), MAX_LEVEL);
    }

    #[test]
    fn tiers_follow_their_targets() {
        assert_eq!(BadgeId::RetroBeaten.tier_for(0), 0);
        assert_eq!(BadgeId::RetroBeaten.tier_for(10), 2);
        assert_eq!(BadgeId::HoursPlayed.tier_for(10_000), 3);
        assert_eq!(BadgeId::tier_xp(1), 50);
        assert_eq!(BadgeId::tier_xp(3), 200);
    }

    #[test]
    fn summaries_are_checked() {
        let summary = ProgressionSummary {
            level: 2,
            xp: 150,
            badges: vec![EarnedBadge {
                badge: BadgeId::GamesBeaten,
                tier: 1,
                earned_at: 10,
            }],
            goals: vec![GoalProgress {
                kind: GoalKind::BeatGames,
                target: 12,
                progress: 3,
                starts_at: 0,
                ends_at: 100,
            }],
        };
        assert!(is_valid_summary(&summary));
        let wrong_level = ProgressionSummary {
            level: 40,
            ..summary.clone()
        };
        assert!(!is_valid_summary(&wrong_level));
        let mut repeated = summary.clone();
        repeated.badges.push(repeated.badges[0]);
        assert!(!is_valid_summary(&repeated));
        let mut no_tier = summary;
        no_tier.badges[0].tier = 4;
        assert!(!is_valid_summary(&no_tier));
    }
}
