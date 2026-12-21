//! Yearly recaps from the Depot: what only the Depot knows about a person's
//! year (who they played with, how rare their achievements are there), and
//! the Depot's own year. The launcher adds what it knows locally. See the
//! recaps section of `docs/provider-api.md`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::feed::PersonRef;
use crate::social::PresenceGame;

/// Entries in each Depot recap list.
pub const RECAP_LIST_SIZE: usize = 5;
/// The first year a recap covers.
pub const FIRST_RECAP_YEAR: i32 = 2020;
/// A year's recap opens on this day of December (UTC).
pub const RECAP_OPENS_DECEMBER_DAY: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecapPerson {
    pub person: PersonRef,
    #[ts(type = "number")]
    pub minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecapGame {
    pub game: PresenceGame,
    #[ts(type = "number")]
    pub minutes: i64,
    pub players: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RareAchievement {
    pub game: PresenceGame,
    pub title: String,
    /// People on the Depot who have it, the viewer included.
    pub unlocked_by: u32,
    /// People on the Depot who reported progress in the game.
    pub players: u32,
}

/// `GET /social/recap?year=`: the viewer's year as the Depot saw it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PersonalRecap {
    pub year: i32,
    /// The friend this person played with longest, from played-together entries.
    pub most_played_with: Option<RecapPerson>,
    /// The unlock of the year fewest people on the Depot have.
    pub rarest_achievement: Option<RareAchievement>,
}

/// `GET /social/depot-recap?year=`: only people whose stats are open to the
/// whole community count, by name or in totals; hidden games never do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotRecap {
    pub year: i32,
    #[ts(type = "number")]
    pub total_minutes: i64,
    pub players: u32,
    pub most_played: Vec<RecapGame>,
    pub most_active: Vec<RecapPerson>,
    pub played_together: Vec<RecapGame>,
    pub new_games: u32,
    pub requests_fulfilled: u32,
}

/// Whether `year`'s recap is open at `now`: past years, and the current
/// year from December.
pub fn is_recap_open(year: i32, now: i64) -> bool {
    let (current_year, month, day) = crate::dates::civil_from_unix(now);
    let Ok(current_year) = i32::try_from(current_year) else {
        return false;
    };
    year >= FIRST_RECAP_YEAR
        && (year < current_year
            || (year == current_year && month == 12 && day >= RECAP_OPENS_DECEMBER_DAY))
}

/// The year's first and last second in UTC.
pub fn year_bounds(year: i32) -> (i64, i64) {
    let start =
        crate::dates::days_from_civil(i64::from(year), 1, 1) * crate::dates::SECONDS_PER_DAY;
    let end = crate::dates::days_from_civil(i64::from(year) + 1, 1, 1)
        * crate::dates::SECONDS_PER_DAY
        - 1;
    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::{SECONDS_PER_DAY, days_from_civil};

    #[test]
    fn recaps_open_in_december() {
        let november = days_from_civil(2026, 11, 30) * SECONDS_PER_DAY;
        let december = days_from_civil(2026, 12, 1) * SECONDS_PER_DAY;
        assert!(!is_recap_open(2026, november));
        assert!(is_recap_open(2026, december));
        assert!(is_recap_open(2025, november));
        assert!(!is_recap_open(2027, december));
        assert!(!is_recap_open(1999, december));
    }

    #[test]
    fn a_year_covers_every_second() {
        let (start, end) = year_bounds(2026);
        assert_eq!(start, days_from_civil(2026, 1, 1) * SECONDS_PER_DAY);
        assert_eq!(end + 1, year_bounds(2027).0);
    }
}
