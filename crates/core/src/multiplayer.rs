//! How a game is played together (section 8.16): local co-op, split
//! screen, online, crossplay and player counts, for game night and the
//! multiplayer filters. Also the series a game belongs to and its remakes,
//! remasters and ports.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct Multiplayer {
    /// Together on one machine, cooperating.
    pub local_coop: bool,
    /// Together on one machine, against each other.
    pub local_versus: bool,
    pub split_screen: bool,
    pub online: bool,
    pub online_coop: bool,
    pub lan: bool,
    pub crossplay: bool,
    /// Most players on one machine, when known.
    pub max_local_players: Option<u16>,
    pub max_online_players: Option<u16>,
}

impl Multiplayer {
    /// A game for a couch: two or more people on one machine.
    pub fn is_local_party(&self) -> bool {
        self.local_coop
            || self.local_versus
            || self.split_screen
            || self.max_local_players.is_some_and(|players| players > 1)
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Steam's play mode categories, as the store names them.
    pub fn from_steam_categories<'a>(categories: impl IntoIterator<Item = &'a str>) -> Self {
        let mut modes = Self::default();
        for category in categories {
            match category {
                "Shared/Split Screen Co-op" => {
                    modes.local_coop = true;
                    modes.split_screen = true;
                }
                "Shared/Split Screen PvP" => {
                    modes.local_versus = true;
                    modes.split_screen = true;
                }
                "Shared/Split Screen" => modes.split_screen = true,
                "Online Co-op" => {
                    modes.online = true;
                    modes.online_coop = true;
                }
                "Online PvP" | "MMO" => modes.online = true,
                "LAN Co-op" | "LAN PvP" => modes.lan = true,
                "Cross-Platform Multiplayer" => modes.crossplay = true,
                _ => {}
            }
        }
        modes
    }

    /// Puts IGDB's per-platform modes together: any platform's mode counts,
    /// the largest player counts win.
    pub fn merge(self, other: Self) -> Self {
        let most = |a: Option<u16>, b: Option<u16>| a.max(b);
        Self {
            local_coop: self.local_coop || other.local_coop,
            local_versus: self.local_versus || other.local_versus,
            split_screen: self.split_screen || other.split_screen,
            online: self.online || other.online,
            online_coop: self.online_coop || other.online_coop,
            lan: self.lan || other.lan,
            crossplay: self.crossplay || other.crossplay,
            max_local_players: most(self.max_local_players, other.max_local_players),
            max_online_players: most(self.max_online_players, other.max_online_players),
        }
    }
}

/// A way to play together, for the Library and Discover filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PlayMode {
    /// Two or more on one PC.
    Local,
    /// Four or more on one PC.
    LocalFour,
    SplitScreen,
    Online,
    OnlineCoop,
    Lan,
    Crossplay,
}

/// Local player counts the filters ask about.
const FOUR_PLAYERS: u16 = 4;

impl PlayMode {
    pub fn matches(self, modes: &Multiplayer) -> bool {
        match self {
            Self::Local => modes.is_local_party(),
            Self::LocalFour => modes
                .max_local_players
                .is_some_and(|players| players >= FOUR_PLAYERS),
            Self::SplitScreen => modes.split_screen,
            Self::Online => modes.online,
            Self::OnlineCoop => modes.online_coop,
            Self::Lan => modes.lan,
            Self::Crossplay => modes.crossplay,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RelatedKind {
    Remake,
    Remaster,
    Port,
}

/// Another release of the same game, by name: matched to the library and
/// Discover when shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RelatedGame {
    pub title: String,
    pub kind: RelatedKind,
}

/// The most related titles and series names kept per game.
pub const MAX_RELATED: usize = 20;
pub const MAX_SERIES: usize = 5;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_categories_say_who_plays_where() {
        let modes = Multiplayer::from_steam_categories([
            "Single-player",
            "Shared/Split Screen Co-op",
            "Online PvP",
            "Cross-Platform Multiplayer",
        ]);
        assert!(modes.local_coop && modes.split_screen && modes.online && modes.crossplay);
        assert!(!modes.online_coop && !modes.lan);
        assert!(modes.is_local_party());
        assert!(!Multiplayer::from_steam_categories(["Online Co-op"]).is_local_party());
    }

    #[test]
    fn play_modes_match_what_the_game_offers() {
        let couch = Multiplayer {
            split_screen: true,
            max_local_players: Some(4),
            ..Multiplayer::default()
        };
        assert!(PlayMode::Local.matches(&couch));
        assert!(PlayMode::LocalFour.matches(&couch));
        assert!(PlayMode::SplitScreen.matches(&couch));
        assert!(!PlayMode::Online.matches(&couch));
        let pair = Multiplayer {
            local_coop: true,
            max_local_players: Some(2),
            ..Multiplayer::default()
        };
        assert!(!PlayMode::LocalFour.matches(&pair));
        assert!(!PlayMode::Crossplay.matches(&Multiplayer::default()));
    }

    #[test]
    fn merging_keeps_every_mode_and_the_largest_counts() {
        let a = Multiplayer {
            local_coop: true,
            max_local_players: Some(2),
            ..Multiplayer::default()
        };
        let b = Multiplayer {
            online: true,
            max_local_players: Some(4),
            max_online_players: Some(8),
            ..Multiplayer::default()
        };
        let merged = a.merge(b);
        assert!(merged.local_coop && merged.online);
        assert_eq!(merged.max_local_players, Some(4));
        assert_eq!(merged.max_online_players, Some(8));
    }
}
