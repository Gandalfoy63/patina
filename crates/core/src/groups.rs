//! Groups on a Depot: a name, members with roles, a chat channel and a
//! shared list of games. A group is private: only its members and the
//! people invited to it see it. See the groups section of
//! `docs/provider-api.md`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::feed::{PersonRef, is_valid_writing};
use crate::social::{PresenceGame, is_valid_text};

pub const MAX_GROUP_NAME_CHARACTERS: usize = 60;
pub const MAX_GROUP_DESCRIPTION_CHARACTERS: usize = 1000;
pub const MAX_GROUP_MEMBERS: i64 = 200;
/// Groups one person may own.
pub const MAX_OWNED_GROUPS: i64 = 20;
pub const MAX_GROUP_GAMES: i64 = 500;
/// Invites a group may have waiting at once.
pub const MAX_PENDING_GROUP_INVITES: i64 = 100;
pub const GROUP_PAGE_SIZE: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GroupRole {
    Member,
    /// Invites and removes members, edits the group, deletes messages.
    Moderator,
    /// One per group: everything a moderator does, plus roles and deleting the group.
    Owner,
}

impl GroupRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Moderator => "moderator",
            Self::Owner => "owner",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "member" => Some(Self::Member),
            "moderator" => Some(Self::Moderator),
            "owner" => Some(Self::Owner),
            _ => None,
        }
    }

    pub fn can_moderate(self) -> bool {
        self >= Self::Moderator
    }
}

/// One group in the viewer's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupSummary {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub description: String,
    /// A game from the group's list whose art heads the group.
    pub banner: Option<PresenceGame>,
    pub member_count: u32,
    /// Empty when the viewer is only invited.
    pub my_role: Option<GroupRole>,
    pub unread: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupMember {
    pub person: PersonRef,
    pub role: GroupRole,
    #[ts(type = "number")]
    pub joined_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupGame {
    pub game: PresenceGame,
    pub added_by: PersonRef,
    #[ts(type = "number")]
    pub added_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupDetail {
    pub summary: GroupSummary,
    pub members: Vec<GroupMember>,
    pub games: Vec<GroupGame>,
    /// People invited and not yet in, for moderators; empty for others.
    pub invited: Vec<PersonRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupUpdate {
    pub name: String,
    pub description: String,
    /// A game key from the group's list, or none.
    pub banner_game_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupRoleUpdate {
    /// Owner hands the group over; the old owner becomes a moderator.
    pub role: GroupRole,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupGameUpdate {
    pub game: PresenceGame,
    pub is_added: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupMessage {
    #[ts(type = "number")]
    pub id: i64,
    pub author: PersonRef,
    /// Empty once deleted, by its author or a moderator.
    pub body: String,
    pub game: Option<PresenceGame>,
    pub is_deleted: bool,
    #[ts(type = "number")]
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupMessagePage {
    /// Oldest first.
    pub messages: Vec<GroupMessage>,
    #[ts(type = "number | null")]
    pub next_before: Option<i64>,
}

pub const MAX_EVENT_TITLE_CHARACTERS: usize = 100;
pub const MIN_EVENT_MINUTES: u32 = 15;
pub const MAX_EVENT_MINUTES: u32 = 12 * 60;
/// How far ahead an event may be planned.
pub const MAX_EVENT_DAYS_AHEAD: i64 = 365;
/// Upcoming events one group may have.
pub const MAX_UPCOMING_EVENTS: i64 = 50;
/// The reminder goes out this long before an event starts.
pub const EVENT_REMINDER_SECONDS: i64 = 15 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Rsvp {
    Going,
    Maybe,
    NotGoing,
}

impl Rsvp {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Going => "going",
            Self::Maybe => "maybe",
            Self::NotGoing => "not_going",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "going" => Some(Self::Going),
            "maybe" => Some(Self::Maybe),
            "not_going" => Some(Self::NotGoing),
            _ => None,
        }
    }
}

/// A scheduled game night in a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GroupEvent {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub group_id: i64,
    pub group_name: String,
    pub title: String,
    pub game: Option<PresenceGame>,
    #[ts(type = "number")]
    pub starts_at: i64,
    pub duration_minutes: u32,
    pub created_by: PersonRef,
    pub going: Vec<PersonRef>,
    pub maybe: Vec<PersonRef>,
    pub not_going: u32,
    pub my_rsvp: Option<Rsvp>,
    /// The viewer created it or moderates the group.
    pub can_edit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewGroupEvent {
    pub title: String,
    pub game: Option<PresenceGame>,
    #[ts(type = "number")]
    pub starts_at: i64,
    pub duration_minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RsvpUpdate {
    /// Empty takes the answer back.
    pub rsvp: Option<Rsvp>,
}

/// Checks an event against the clock: it starts in the next year, not in the past.
pub fn is_valid_event(event: &NewGroupEvent, now: i64) -> bool {
    const SECONDS_PER_DAY: i64 = 24 * 60 * 60;
    is_valid_writing(&event.title, MAX_EVENT_TITLE_CHARACTERS)
        && !event.title.contains('\n')
        && event.game.as_ref().is_none_or(crate::social::is_valid_game)
        && (MIN_EVENT_MINUTES..=MAX_EVENT_MINUTES).contains(&event.duration_minutes)
        && event.starts_at >= now
        && event.starts_at <= now + MAX_EVENT_DAYS_AHEAD * SECONDS_PER_DAY
}

pub fn is_valid_group(update: &GroupUpdate) -> bool {
    is_valid_writing(&update.name, MAX_GROUP_NAME_CHARACTERS)
        && !update.name.contains('\n')
        && is_valid_text(&update.description, MAX_GROUP_DESCRIPTION_CHARACTERS, true)
        && update
            .banner_game_key
            .as_deref()
            .is_none_or(crate::saves::is_valid_game_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(name: &str) -> GroupUpdate {
        GroupUpdate {
            name: name.to_owned(),
            description: String::new(),
            banner_game_key: None,
        }
    }

    #[test]
    fn groups_need_a_one_line_name() {
        assert!(is_valid_group(&group("Friday racers")));
        assert!(!is_valid_group(&group("  ")));
        assert!(!is_valid_group(&group("Two\nlines")));
        assert!(!is_valid_group(&group(
            &"a".repeat(MAX_GROUP_NAME_CHARACTERS + 1)
        )));
    }

    #[test]
    fn events_start_in_the_coming_year() {
        let now = 1_800_000_000;
        let event = |starts_at, duration_minutes| NewGroupEvent {
            title: "Kart night".to_owned(),
            game: None,
            starts_at,
            duration_minutes,
        };
        assert!(is_valid_event(&event(now + 3600, 120), now));
        assert!(!is_valid_event(&event(now - 1, 120), now), "in the past");
        assert!(
            !is_valid_event(&event(now + 400 * 86_400, 120), now),
            "too far"
        );
        assert!(!is_valid_event(&event(now + 3600, 5), now), "too short");
        assert!(!is_valid_event(
            &event(now + 3600, MAX_EVENT_MINUTES + 1),
            now
        ));
    }

    #[test]
    fn roles_order_by_power() {
        assert!(GroupRole::Owner.can_moderate());
        assert!(GroupRole::Moderator.can_moderate());
        assert!(!GroupRole::Member.can_moderate());
        for role in [GroupRole::Member, GroupRole::Moderator, GroupRole::Owner] {
            assert_eq!(GroupRole::parse(role.as_str()), Some(role));
        }
    }
}
