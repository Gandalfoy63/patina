//! Requests: people linked to a Depot ask its owner for a game or a system
//! file. See the requests section of `docs/provider-api.md`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::platform::Platform;
use crate::system::SystemFileKind;

/// Longest title a request may carry.
pub const MAX_REQUEST_TITLE_CHARACTERS: usize = 200;
/// Longest note a person may add for the owner.
pub const MAX_REQUEST_NOTE_CHARACTERS: usize = 500;
/// Longest reason the owner may give when declining.
pub const MAX_DECLINE_REASON_CHARACTERS: usize = 300;
/// Requests one person may follow while they are open.
pub const MAX_OPEN_REQUESTS_PER_PERSON: u32 = 25;

/// What is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RequestKind {
    Game,
    SystemFile,
}

impl RequestKind {
    pub fn as_text(self) -> &'static str {
        match self {
            Self::Game => "game",
            Self::SystemFile => "system_file",
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "game" => Some(Self::Game),
            "system_file" => Some(Self::SystemFile),
            _ => None,
        }
    }
}

/// Where a request is. A request the owner fulfils by hand goes requested,
/// approved, ready. One handled by Questarr also goes through searching,
/// found, downloading and importing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RequestStatus {
    Requested,
    Approved,
    Searching,
    Found,
    Downloading,
    Importing,
    Ready,
    Declined,
    /// Everyone who asked withdrew before the owner fulfilled it.
    Cancelled,
}

impl RequestStatus {
    pub const ALL: [Self; 9] = [
        Self::Requested,
        Self::Approved,
        Self::Searching,
        Self::Found,
        Self::Downloading,
        Self::Importing,
        Self::Ready,
        Self::Declined,
        Self::Cancelled,
    ];

    pub fn as_text(self) -> &'static str {
        match self {
            Self::Requested => "requested",
            Self::Approved => "approved",
            Self::Searching => "searching",
            Self::Found => "found",
            Self::Downloading => "downloading",
            Self::Importing => "importing",
            Self::Ready => "ready",
            Self::Declined => "declined",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_text() == text)
    }

    /// Still waiting on the owner or on a download.
    pub fn is_open(self) -> bool {
        !matches!(self, Self::Ready | Self::Declined | Self::Cancelled)
    }
}

/// One step of a request's timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RequestEvent {
    pub status: RequestStatus,
    #[ts(type = "number")]
    pub at: i64,
}

/// `POST /api/v1/requests`. A game request names the game; a system file
/// request names the kind, and its platform follows from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateRequest {
    pub kind: RequestKind,
    /// The game's title. Ignored for system files.
    #[serde(default)]
    pub title: String,
    pub platform: Platform,
    /// The launcher's catalog key, such as `steam:620`, so two people asking
    /// for the same game join one request.
    #[serde(default)]
    pub catalog_key: Option<String>,
    #[serde(default)]
    pub system_kind: Option<SystemFileKind>,
    #[serde(default)]
    pub note: Option<String>,
}

/// A request as the person who follows it sees it. Who else follows it is
/// never shown, only how many.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotRequest {
    #[ts(type = "number")]
    pub id: i64,
    pub kind: RequestKind,
    pub title: String,
    pub platform: Platform,
    pub catalog_key: Option<String>,
    pub system_kind: Option<SystemFileKind>,
    pub status: RequestStatus,
    /// Download progress from 0 to 1, while the Depot downloads it.
    pub progress: Option<f32>,
    /// The game to download once it is ready.
    pub game_id: Option<String>,
    pub decline_reason: Option<String>,
    /// False when this person joined someone else's request with Notify me.
    pub is_requester: bool,
    pub follower_count: u32,
    pub events: Vec<RequestEvent>,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number")]
    pub updated_at: i64,
}

/// `GET /api/v1/requests/open?catalog_key=`: whether someone already asked
/// for this game, so the launcher offers Notify me in place of Request game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OpenRequest {
    #[ts(type = "number")]
    pub id: i64,
    pub status: RequestStatus,
}

/// Someone who follows a request, as the owner sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RequestFollower {
    #[ts(type = "number")]
    pub user_id: i64,
    pub display_name: String,
    pub is_requester: bool,
    pub note: Option<String>,
    #[ts(type = "number")]
    pub followed_at: i64,
}

/// `GET /api/v1/admin/requests`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminRequest {
    #[ts(type = "number")]
    pub id: i64,
    pub kind: RequestKind,
    pub title: String,
    pub platform: Platform,
    pub catalog_key: Option<String>,
    pub system_kind: Option<SystemFileKind>,
    pub status: RequestStatus,
    pub progress: Option<f32>,
    pub game_id: Option<String>,
    pub decline_reason: Option<String>,
    /// Why an automatic search or download is stuck, for the owner.
    #[serde(default)]
    pub acquisition_note: Option<crate::acquisition::AcquisitionNote>,
    pub followers: Vec<RequestFollower>,
    pub events: Vec<RequestEvent>,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number")]
    pub updated_at: i64,
}

/// `POST /api/v1/admin/requests/{id}/decline`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeclineRequest {
    #[serde(default)]
    pub reason: Option<String>,
}

/// `POST /api/v1/admin/requests/{id}/fulfil`: the game that answers it. A
/// system file request needs none: system files follow game access.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FulfilRequest {
    #[serde(default)]
    pub game_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses_round_trip_through_text() {
        for status in RequestStatus::ALL {
            assert_eq!(RequestStatus::from_text(status.as_text()), Some(status));
            let json = serde_json::to_string(&status).unwrap();
            assert_eq!(json, format!("\"{}\"", status.as_text()));
        }
        assert_eq!(RequestStatus::from_text("lost"), None);
    }

    #[test]
    fn only_ready_declined_and_cancelled_are_closed() {
        let closed: Vec<_> = RequestStatus::ALL
            .into_iter()
            .filter(|status| !status.is_open())
            .collect();
        assert_eq!(
            closed,
            vec![
                RequestStatus::Ready,
                RequestStatus::Declined,
                RequestStatus::Cancelled
            ]
        );
    }
}
