//! Signing in to a Depot with Discord. The launcher holds a random verifier
//! and sends only its SHA-256 (the challenge) when it opens the sign-in in
//! the browser. Discord's answer comes back to the launcher as a one-time
//! code in a `patina://depot/login` link, which is worth nothing without the
//! verifier: the launcher trades both for an ordinary client key.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A sign-in must reach Discord's callback within this.
pub const LOGIN_LIFETIME_SECONDS: i64 = 10 * 60;
/// The launcher must trade the one-time code within this.
pub const CODE_LIFETIME_SECONDS: i64 = 5 * 60;
/// Verifiers, challenges, states and codes are 64 lowercase hex digits.
pub const TOKEN_LENGTH: usize = 64;
pub const LOGIN_LINK_PREFIX: &str = "patina://depot/login?";

pub fn is_valid_token(text: &str) -> bool {
    text.len() == TOKEN_LENGTH
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// `GET /api/v1/auth/discord`, before any key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiscordLoginInfo {
    pub is_available: bool,
}

/// `POST /api/v1/auth/discord/exchange`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiscordExchange {
    pub code: String,
    pub verifier: String,
}

/// A new client key for this device, shown once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiscordKey {
    pub key: String,
}

/// Why a sign-in gave no code, in the `status` of the login link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DiscordLoginStatus {
    /// Signed in: the link carries a code.
    SignedIn,
    /// A Discord account the owner has not let in yet; the owner is asked.
    Pending,
    /// The person is disabled on this Depot.
    Refused,
    /// The person said no on Discord.
    Cancelled,
    /// Too slow, or the sign-in was already used.
    Expired,
    /// Discord did not answer as expected.
    Failed,
}

impl DiscordLoginStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SignedIn => "signed_in",
            Self::Pending => "pending",
            Self::Refused => "refused",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::Failed => "failed",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::SignedIn,
            Self::Pending,
            Self::Refused,
            Self::Cancelled,
            Self::Expired,
            Self::Failed,
        ]
        .into_iter()
        .find(|status| status.as_str() == text)
    }
}

/// A Discord account that signed in and waits for the owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiscordAccessRequest {
    #[ts(type = "number")]
    pub id: i64,
    pub discord_name: String,
    #[ts(type = "number")]
    pub created_at: i64,
}

/// `GET /api/v1/admin/discord`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiscordAdmin {
    pub is_configured: bool,
    /// The address to add as a redirect in the Discord developer portal.
    pub redirect_url: Option<String>,
    pub requests: Vec<DiscordAccessRequest>,
}

/// `POST /api/v1/admin/discord/requests/{id}/approve`: link the account to a
/// person, or create one with `username`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ApproveDiscordRequest {
    #[ts(type = "number | null")]
    pub user_id: Option<i64>,
    pub username: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_lowercase_hex_of_one_length() {
        assert!(is_valid_token(&"a1".repeat(32)));
        assert!(!is_valid_token(&"A1".repeat(32)));
        assert!(!is_valid_token(&"a1".repeat(31)));
        assert!(!is_valid_token(&"g1".repeat(32)));
    }

    #[test]
    fn statuses_round_trip() {
        for status in [
            "signed_in",
            "pending",
            "refused",
            "cancelled",
            "expired",
            "failed",
        ] {
            assert_eq!(DiscordLoginStatus::parse(status).unwrap().as_str(), status);
        }
        assert_eq!(DiscordLoginStatus::parse("other"), None);
    }
}
