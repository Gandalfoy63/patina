//! Direct messages between friends on the same Depot, and the owner's
//! moderation of them. See the chat section of `docs/provider-api.md`. The
//! owner never reads conversations: only messages someone reported.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::feed::{PersonRef, is_valid_writing};
use crate::social::{PresenceGame, is_valid_game};

pub const MAX_MESSAGE_CHARACTERS: usize = 2000;
/// Messages in one page of a conversation.
pub const CHAT_PAGE_SIZE: usize = 50;
/// Messages one person may send per minute, across conversations.
pub const MESSAGES_PER_MINUTE: i64 = 30;
pub const MAX_MUTE_HOURS: u32 = 24 * 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChatMessage {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub from_user_id: i64,
    /// Empty once deleted, by its sender or the owner.
    pub body: String,
    pub game: Option<PresenceGame>,
    pub is_deleted: bool,
    #[ts(type = "number")]
    pub created_at: i64,
}

/// One conversation in the viewer's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Conversation {
    pub person: PersonRef,
    pub last_message: Option<ChatMessage>,
    pub unread: u32,
    /// Messages can go both ways: they are friends and neither blocked the other.
    pub can_send: bool,
    /// The viewer blocked this person.
    pub is_blocked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChatPage {
    /// Oldest first.
    pub messages: Vec<ChatMessage>,
    /// Pass as `before_id` for older messages; empty at the start.
    #[ts(type = "number | null")]
    pub next_before: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewChatMessage {
    pub body: String,
    pub game: Option<PresenceGame>,
}

/// What stops the viewer sending, in `ChatStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ChatLimit {
    /// The owner turned chat off for this key.
    KeyDisabled,
    /// The owner muted this person until `muted_until`.
    Muted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChatStatus {
    pub limit: Option<ChatLimit>,
    #[ts(type = "number | null")]
    pub muted_until: Option<i64>,
    pub unread: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BlockUpdate {
    pub is_blocked: bool,
}

/// A reported message, for the owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChatReport {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub message_id: i64,
    pub from: PersonRef,
    pub to: PersonRef,
    pub body: String,
    pub is_deleted: bool,
    #[ts(type = "number")]
    pub sent_at: i64,
    #[ts(type = "number")]
    pub reported_at: i64,
}

/// `PATCH /api/v1/admin/keys/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateKeyRequest {
    pub can_chat: bool,
}

pub fn is_valid_message(message: &NewChatMessage) -> bool {
    is_valid_writing(&message.body, MAX_MESSAGE_CHARACTERS)
        && message.game.as_ref().is_none_or(is_valid_game)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_need_text() {
        let message = NewChatMessage {
            body: "Netplay tonight?".to_owned(),
            game: None,
        };
        assert!(is_valid_message(&message));
        assert!(!is_valid_message(&NewChatMessage {
            body: " \n ".to_owned(),
            game: None,
        }));
        assert!(!is_valid_message(&NewChatMessage {
            body: "a".repeat(MAX_MESSAGE_CHARACTERS + 1),
            game: None,
        }));
    }
}
