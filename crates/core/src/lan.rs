//! LAN downloads: launchers that share installed Depot builds register with
//! the Depot, which hands downloaders the peers and tickets they may use.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How long a ticket lets a downloader fetch one build from one peer.
pub const LAN_TICKET_SECONDS: i64 = 10 * 60;
/// A peer that has not registered again for this long is left out.
pub const LAN_PEER_STALE_SECONDS: i64 = 3 * 60;
/// How often a sharing launcher registers again.
pub const LAN_REGISTER_SECONDS: u64 = 60;
pub const MAX_LAN_ADDRESSES: usize = 8;
pub const MAX_LAN_SHARED_BUILDS: usize = 5_000;
/// Peers offered for one download.
pub const MAX_LAN_PEERS: usize = 4;
/// The path prefix a sharing launcher serves.
pub const LAN_FILE_PATH: &str = "/lan/v1/builds";

/// Who may download from a sharing launcher.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LanScope {
    /// Launchers linked to the same Depot person.
    #[default]
    OwnDevices,
    /// Anyone the Depot lets download the build.
    DepotPeople,
}

impl LanScope {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OwnDevices => "own_devices",
            Self::DepotPeople => "depot_people",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "own_devices" => Some(Self::OwnDevices),
            "depot_people" => Some(Self::DepotPeople),
            _ => None,
        }
    }
}

/// `PUT /lan/peer`: a sharing launcher says where it is and what it has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanRegistration {
    pub addresses: Vec<String>,
    pub port: u16,
    /// SHA-256 of its certificate, lowercase hex.
    pub fingerprint: String,
    pub scope: LanScope,
    pub build_ids: Vec<String>,
}

/// One peer a downloader may use, from `GET /lan/peers`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanPeer {
    pub addresses: Vec<String>,
    pub port: u16,
    pub fingerprint: String,
    /// Sent as the bearer token to that peer only.
    pub ticket: String,
    pub expires_at: i64,
}

/// `POST /lan/tickets/check`: a sharer asks whether a ticket is good.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanTicketCheck {
    pub ticket: String,
}

/// What a good ticket allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanTicketGrant {
    pub build_id: String,
    pub expires_at: i64,
}

/// A LAN address: private IPv4, IPv6 unique local, or link-local. A Depot
/// never points a downloader at the internet.
pub fn is_lan_address(text: &str) -> bool {
    match text.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => ip.is_private() || ip.is_link_local(),
        Ok(IpAddr::V6(ip)) => {
            let first = ip.segments()[0];
            (first & 0xfe00) == 0xfc00 || ip.is_unicast_link_local()
        }
        Err(_) => false,
    }
}

pub fn is_valid_fingerprint(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lan_addresses_are_accepted() {
        for address in [
            "192.168.1.20",
            "10.0.0.5",
            "172.16.3.4",
            "169.254.1.1",
            "fd12::1",
            "fe80::1",
        ] {
            assert!(is_lan_address(address), "{address}");
        }
        for address in [
            "8.8.8.8",
            "127.0.0.1",
            "2001:db8::1",
            "::1",
            "example.com",
            "192.168.1.20:80",
        ] {
            assert!(!is_lan_address(address), "{address}");
        }
    }

    #[test]
    fn scopes_round_trip() {
        for scope in [LanScope::OwnDevices, LanScope::DepotPeople] {
            assert_eq!(LanScope::parse(scope.as_str()), Some(scope));
        }
        assert_eq!(LanScope::parse("everyone"), None);
    }
}
