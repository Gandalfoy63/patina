//! Netplay sessions and game invites between friends. Patina never relays
//! game traffic: the friend connects to the host directly, on the home
//! network or over a VPN such as Tailscale.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::feed::PersonRef;
use crate::social::{PresenceGame, is_valid_game};

/// RetroArch's netplay port.
pub const DEFAULT_NETPLAY_PORT: u16 = 55435;
/// An invite nobody answered is gone after this long.
pub const INVITE_LIFETIME_SECONDS: i64 = 30 * 60;
/// Friends one invite can go to at once.
pub const MAX_INVITEES: usize = 8;
const LOWEST_USER_PORT: u16 = 1024;
const MAX_NICKNAME_CHARACTERS: usize = 32;

/// Where a host waits for players.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetplayHost {
    /// An IP address the friend can reach.
    pub address: String,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum NetplayRole {
    Host,
    Join { address: String },
}

/// How an emulator starts a game for netplay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NetplaySession {
    pub role: NetplayRole,
    pub port: u16,
    pub nickname: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameInvite {
    #[ts(type = "number")]
    pub id: i64,
    pub from: PersonRef,
    pub game: PresenceGame,
    pub netplay: Option<NetplayHost>,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number")]
    pub expires_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewInvite {
    #[ts(type = "Array<number>")]
    pub to_user_ids: Vec<i64>,
    pub game: PresenceGame,
    pub netplay: Option<NetplayHost>,
}

/// An IP literal on a network a friend can reach: private, carrier-grade NAT
/// (Tailscale uses 100.64.0.0/10) or a global address. Never loopback,
/// unspecified, multicast or link-local.
pub fn is_reachable_address(address: &str) -> bool {
    let Ok(ip) = address.parse::<IpAddr>() else {
        return false;
    };
    match ip {
        IpAddr::V4(v4) => {
            !(v4.is_loopback()
                || v4.is_unspecified()
                || v4.is_multicast()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation())
        }
        IpAddr::V6(v6) => {
            let is_link_local = (v6.segments()[0] & 0xffc0) == 0xfe80;
            !(v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() || is_link_local)
        }
    }
}

pub fn is_valid_host(host: &NetplayHost) -> bool {
    is_reachable_address(&host.address) && host.port >= LOWEST_USER_PORT
}

pub fn is_valid_session(session: &NetplaySession) -> bool {
    // Never shaped like a command-line option.
    let is_nickname_valid = !session.nickname.trim().is_empty()
        && !session.nickname.starts_with('-')
        && session.nickname.chars().count() <= MAX_NICKNAME_CHARACTERS
        && session
            .nickname
            .chars()
            .all(|character| character.is_alphanumeric() || " _-.".contains(character));
    let is_role_valid = match &session.role {
        NetplayRole::Host => true,
        NetplayRole::Join { address } => is_reachable_address(address),
    };
    is_nickname_valid && is_role_valid && session.port >= LOWEST_USER_PORT
}

pub fn is_valid_invite(invite: &NewInvite) -> bool {
    !invite.to_user_ids.is_empty()
        && invite.to_user_ids.len() <= MAX_INVITEES
        && is_valid_game(&invite.game)
        && invite.netplay.as_ref().is_none_or(is_valid_host)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts_must_be_reachable() {
        for address in [
            "192.168.1.20",
            "100.101.102.103",
            "10.0.0.2",
            "2001:4860::1",
        ] {
            assert!(is_reachable_address(address), "{address}");
        }
        for address in [
            "127.0.0.1",
            "0.0.0.0",
            "169.254.1.1",
            "fe80::1",
            "::1",
            "localhost",
            "a; rm",
        ] {
            assert!(!is_reachable_address(address), "{address}");
        }
        assert!(!is_valid_host(&NetplayHost {
            address: "192.168.1.20".to_owned(),
            port: 80,
        }));
    }

    #[test]
    fn nicknames_stay_plain() {
        let session = NetplaySession {
            role: NetplayRole::Join {
                address: "192.168.1.20".to_owned(),
            },
            port: DEFAULT_NETPLAY_PORT,
            nickname: "Sam K.".to_owned(),
        };
        assert!(is_valid_session(&session));
        assert!(!is_valid_session(&NetplaySession {
            nickname: "--config /etc".to_owned(),
            ..session.clone()
        }));
        assert!(!is_valid_session(&NetplaySession {
            nickname: "-H".to_owned(),
            ..session.clone()
        }));
        assert!(!is_valid_session(&NetplaySession {
            nickname: String::new(),
            ..session
        }));
    }
}
