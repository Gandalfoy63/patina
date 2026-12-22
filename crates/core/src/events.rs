//! Live events the Depot pushes to linked launchers over the WebSocket at
//! `GET /api/v1/events`. See `docs/provider-api.md`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::api::AlertKind;
use crate::requests::RequestStatus;

/// Seconds between the Depot's pings. A launcher that hears nothing for
/// three of them reconnects.
pub const PING_INTERVAL_SECONDS: u64 = 30;

/// One message from the Depot. Events carry no file paths or other people's
/// names: only what the receiving person may already see.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum LiveEvent {
    /// A request this person follows changed status.
    RequestChanged {
        #[ts(type = "number")]
        request_id: i64,
        title: String,
        status: RequestStatus,
    },
    /// Games, builds or access changed: sync the catalog to see what is new.
    LibraryChanged,
    /// Friends, presence or a profile changed: refresh people and profiles.
    /// It names nobody; the next fetch applies privacy.
    SocialChanged,
    /// The activity feed or a game's reviews changed: refetch them. It names
    /// nobody and nothing; the next fetch applies privacy.
    FeedChanged,
    /// A message arrived in a conversation of this person, or one of theirs
    /// was deleted or read. `user_id` is the other person.
    ChatChanged {
        #[ts(type = "number")]
        user_id: i64,
        /// A new message from them, worth a notification.
        is_new_message: bool,
    },
    /// A friend invited this person to play.
    InviteReceived {
        #[ts(type = "number")]
        invite_id: i64,
    },
    /// Someone sent this person a friend request.
    FriendRequestReceived {
        #[ts(type = "number")]
        user_id: i64,
    },
    /// A group of this person changed: members, games, or a message.
    GroupChanged {
        #[ts(type = "number")]
        group_id: i64,
        /// A new message from someone else, worth a notification.
        is_new_message: bool,
    },
    /// A group event this person answered going or maybe is close or starting.
    EventReminder {
        #[ts(type = "number")]
        event_id: i64,
        is_starting: bool,
    },
    /// A challenge this person can see was set or removed.
    ChallengesChanged,
    /// Someone invited this person to a group.
    GroupInviteReceived {
        #[ts(type = "number")]
        group_id: i64,
    },
    /// A friend sent this person a save state, or one of theirs was taken
    /// back or removed.
    SaveStatesChanged { is_new: bool },
    /// A remote install of this person was asked for, changed or ended:
    /// launchers fetch their queue, phones refresh progress.
    RemoteInstallsChanged,
    /// A health alert, for the people the owner chose to alert. Only its
    /// kind: the subject may be a storage path, which never leaves the Depot.
    Alert { kind: AlertKind },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_tagged_by_type() {
        let event = LiveEvent::RequestChanged {
            request_id: 4,
            title: "Celeste".to_owned(),
            status: RequestStatus::Ready,
        };
        let json = serde_json::to_string(&event).unwrap();
        assert_eq!(
            json,
            r#"{"type":"request_changed","request_id":4,"title":"Celeste","status":"ready"}"#
        );
        assert_eq!(
            serde_json::to_string(&LiveEvent::LibraryChanged).unwrap(),
            r#"{"type":"library_changed"}"#
        );
        let back: LiveEvent = serde_json::from_str(&json).unwrap();
        assert_eq!(back, event);
    }
}
