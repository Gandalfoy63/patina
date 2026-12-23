//! Social features between people on the same Depot: profiles, friends,
//! presence and privacy. See the social section of `docs/provider-api.md`.
//! The Depot applies privacy to every response and live event.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A launcher reports presence this often while linked.
pub const PRESENCE_REPORT_SECONDS: u64 = 60;
/// Presence older than this means the launcher went away: offline.
pub const PRESENCE_STALE_SECONDS: i64 = 180;
pub const MAX_STATUS_CHARACTERS: usize = 120;
pub const MAX_BIO_CHARACTERS: usize = 1000;
pub const MAX_GAME_TITLE_CHARACTERS: usize = 200;
pub const MAX_HIDDEN_GAMES: usize = 2000;

/// Who sees a section of a profile.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Visibility {
    /// Everyone with access to the Depot.
    Community,
    #[default]
    Friends,
    Me,
}

impl Visibility {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Community => "community",
            Self::Friends => "friends",
            Self::Me => "me",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "community" => Some(Self::Community),
            "friends" => Some(Self::Friends),
            "me" => Some(Self::Me),
            _ => None,
        }
    }

    /// Whether a viewer sees this section of someone else's profile.
    pub fn allows(self, is_self: bool, is_friend: bool) -> bool {
        match self {
            Self::Community => true,
            Self::Friends => is_self || is_friend,
            Self::Me => is_self,
        }
    }
}

/// Visibility per profile section, plus invisible mode.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PrivacySettings {
    /// Status message and bio.
    pub profile: Visibility,
    /// Playtime totals and recent games.
    pub stats: Visibility,
    /// Presence (what is being played) and the activity feed.
    pub activity: Visibility,
    pub played_together: Visibility,
    /// Appear offline: no presence at all, and no Discord Rich Presence.
    pub is_invisible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PresenceState {
    Online,
    Away,
    Playing,
}

/// The game being played, as every launcher names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PresenceGame {
    /// The game across computers and stores: `pc:hollow knight`.
    pub game_key: String,
    pub title: String,
    /// A platform folder name: `pc`, `switch`.
    pub platform: String,
}

/// What a launcher tells the Depot about its person, every
/// `PRESENCE_REPORT_SECONDS` and on each change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PresenceReport {
    pub state: PresenceState,
    /// Set when `state` is `playing`.
    pub game: Option<PresenceGame>,
}

/// Someone's presence as a viewer may see it. Offline people have none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Presence {
    pub state: PresenceState,
    /// Hidden games and hidden activity leave this out.
    pub game: Option<PresenceGame>,
    /// Unix seconds: when this state or game started.
    #[ts(type = "number")]
    pub since: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Friendship {
    /// The viewer.
    Me,
    None,
    Friends,
    /// The viewer asked; waiting for an answer.
    RequestSent,
    /// They asked the viewer.
    RequestReceived,
}

/// Someone on the Depot, in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Person {
    #[ts(type = "number")]
    pub id: i64,
    pub username: String,
    pub display_name: String,
    /// Changes with the picture `GET /social/people/{id}/avatar` serves;
    /// empty without one.
    #[serde(default)]
    #[ts(type = "number | null")]
    pub avatar_changed_at: Option<i64>,
    pub friendship: Friendship,
    pub presence: Option<Presence>,
    /// Empty when the profile section is hidden from the viewer.
    pub status_message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct People {
    pub friends: Vec<Person>,
    pub incoming: Vec<Person>,
    pub outgoing: Vec<Person>,
    /// Everyone else on the Depot.
    pub community: Vec<Person>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecentGame {
    pub game_key: String,
    pub title: String,
    pub platform: String,
    #[ts(type = "number")]
    pub minutes: i64,
    #[ts(type = "number")]
    pub last_played: i64,
}

/// Play recorded by the Depot from presence, for the profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProfileStats {
    #[ts(type = "number")]
    pub total_minutes: i64,
    #[ts(type = "number")]
    pub games_played: i64,
    pub recent: Vec<RecentGame>,
}

/// A profile page, with what the viewer may not see left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PersonProfile {
    pub person: Person,
    /// Empty when hidden from the viewer.
    pub bio: String,
    /// Unix seconds.
    #[ts(type = "number")]
    pub member_since: i64,
    pub stats: Option<ProfileStats>,
    /// Level, badges and goals, shown with the stats.
    pub progression: Option<crate::progression::ProgressionSummary>,
}

/// The viewer's own profile and settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MyProfile {
    /// The RetroAchievements username this person gave.
    #[serde(default)]
    pub retro_user: Option<String>,
    pub profile: PersonProfile,
    pub privacy: PrivacySettings,
    pub hidden_games: Vec<String>,
}

/// Largest profile picture, in bytes. Clients make it small before sending.
pub const MAX_AVATAR_BYTES: usize = 256 * 1024;

/// `PUT /social/me/retroachievements`. Empty to stop sharing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RetroUserUpdate {
    pub user: Option<String>,
}

/// `GET /social/people/{id}/retroachievements`, read from
/// RetroAchievements with the Depot's key. Emulators submit the unlocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RetroProfile {
    pub user: String,
    /// Hardcore points.
    #[ts(type = "number")]
    pub points: i64,
    #[ts(type = "number")]
    pub softcore_points: i64,
    /// Unlocks of the last 30 days, newest first.
    pub recent: Vec<RetroUnlock>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RetroUnlock {
    pub title: String,
    pub description: String,
    pub game_title: String,
    pub console: String,
    pub points: u32,
    pub is_hardcore: bool,
    /// As RetroAchievements writes it: `2026-12-23 14:05:00`, UTC.
    pub unlocked_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProfileUpdate {
    pub status_message: String,
    pub bio: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HiddenGameUpdate {
    pub game_key: String,
    pub is_hidden: bool,
}

/// Free text: no control characters except line breaks in a bio.
/// The viewer's public profile page: off by default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PublicLinkStatus {
    pub is_on: bool,
    #[ts(type = "number | null")]
    pub created_at: Option<i64>,
}

/// A new secret link, shown once: the Depot keeps only its hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PublicLink {
    /// The page's path on the Depot, `/p/` and 64 hex digits.
    pub path: String,
}

pub fn is_valid_text(text: &str, max_characters: usize, allows_lines: bool) -> bool {
    text.chars().count() <= max_characters
        && !text
            .chars()
            .any(|character| character.is_control() && !(allows_lines && character == '\n'))
}

pub fn is_valid_presence(report: &PresenceReport) -> bool {
    match (&report.state, &report.game) {
        (PresenceState::Playing, Some(game)) => is_valid_game(game),
        (PresenceState::Playing, None) => false,
        (_, game) => game.is_none(),
    }
}

/// A game a launcher names: in presence, a post or a review.
pub fn is_valid_game(game: &PresenceGame) -> bool {
    crate::saves::is_valid_game_key(&game.game_key)
        && !game.title.trim().is_empty()
        && is_valid_text(&game.title, MAX_GAME_TITLE_CHARACTERS, false)
        && is_platform_name(&game.platform)
}

fn is_platform_name(platform: &str) -> bool {
    !platform.is_empty()
        && platform.len() <= 32
        && platform.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '-'
                || character == '_'
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_follows_friendship() {
        assert!(Visibility::Community.allows(false, false));
        assert!(!Visibility::Friends.allows(false, false));
        assert!(Visibility::Friends.allows(false, true));
        assert!(Visibility::Friends.allows(true, false));
        assert!(!Visibility::Me.allows(false, true));
        assert!(Visibility::Me.allows(true, false));
        assert_eq!(Visibility::parse("friends"), Some(Visibility::Friends));
        assert_eq!(Visibility::parse("everyone"), None);
    }

    #[test]
    fn presence_needs_a_game_only_when_playing() {
        let game = PresenceGame {
            game_key: "pc:hollow knight".to_owned(),
            title: "Hollow Knight".to_owned(),
            platform: "pc".to_owned(),
        };
        let playing = PresenceReport {
            state: PresenceState::Playing,
            game: Some(game.clone()),
        };
        assert!(is_valid_presence(&playing));
        assert!(!is_valid_presence(&PresenceReport {
            state: PresenceState::Playing,
            game: None
        }));
        assert!(!is_valid_presence(&PresenceReport {
            state: PresenceState::Online,
            game: Some(game.clone())
        }));
        assert!(!is_valid_presence(&PresenceReport {
            state: PresenceState::Playing,
            game: Some(PresenceGame {
                title: "Bad\u{7}".to_owned(),
                ..game
            })
        }));
    }

    #[test]
    fn text_rules() {
        assert!(is_valid_text("Back at 9", MAX_STATUS_CHARACTERS, false));
        assert!(!is_valid_text("two\nlines", MAX_STATUS_CHARACTERS, false));
        assert!(is_valid_text("two\nlines", MAX_BIO_CHARACTERS, true));
        assert!(!is_valid_text(
            &"a".repeat(121),
            MAX_STATUS_CHARACTERS,
            false
        ));
    }
}
