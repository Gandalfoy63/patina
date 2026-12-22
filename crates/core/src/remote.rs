//! Remote installs: a person's phone (or any of their devices) asks the
//! Depot to install a Depot game on one of their own PCs and drives. Each
//! launcher reports itself and its library drives; the Depot passes the
//! request to it and keeps the progress it reports (`docs/decisions.md`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const MAX_DEVICE_NAME_CHARACTERS: usize = 80;
pub const MAX_DRIVES: usize = 16;
pub const MAX_DRIVE_ID_CHARACTERS: usize = 64;
pub const MAX_DRIVE_LABEL_CHARACTERS: usize = 80;
pub const MAX_REMOTE_ERROR_CHARACTERS: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DevicePlatform {
    Windows,
    Linux,
    SteamDeck,
}

impl DevicePlatform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Windows => "windows",
            Self::Linux => "linux",
            Self::SteamDeck => "steam_deck",
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "windows" => Some(Self::Windows),
            "linux" => Some(Self::Linux),
            "steam_deck" => Some(Self::SteamDeck),
            _ => None,
        }
    }
}

/// A library drive, as the launcher shows it: never a full path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DriveReport {
    /// Chosen by the launcher, stable for the drive.
    pub id: String,
    pub label: String,
    #[ts(type = "number")]
    pub free_bytes: i64,
}

/// What a launcher tells the Depot about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DeviceReport {
    pub name: String,
    pub platform: DevicePlatform,
    pub drives: Vec<DriveReport>,
    /// Wired and wireless adapters, `aa:bb:cc:dd:ee:ff`, for Wake-on-LAN.
    #[serde(default)]
    pub mac_addresses: Vec<String>,
}

/// One of the person's PCs: a client key whose launcher reported itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Device {
    #[ts(type = "number")]
    pub key_id: i64,
    pub name: String,
    pub platform: DevicePlatform,
    pub drives: Vec<DriveReport>,
    #[ts(type = "number | null")]
    pub last_seen_at: Option<i64>,
    #[ts(type = "number")]
    pub reported_at: i64,
    /// The device asking.
    pub is_this_device: bool,
    /// The Depot sends Wake-on-LAN and knows this PC's adapters.
    #[serde(default)]
    pub can_wake: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum RemoteInstallState {
    Queued,
    Downloading,
    Installed,
    Failed,
    Cancelled,
}

impl RemoteInstallState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Downloading => "downloading",
            Self::Installed => "installed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "queued" => Some(Self::Queued),
            "downloading" => Some(Self::Downloading),
            "installed" => Some(Self::Installed),
            "failed" => Some(Self::Failed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Nothing changes after this.
    pub fn is_final(self) -> bool {
        matches!(self, Self::Installed | Self::Failed | Self::Cancelled)
    }

    /// The target launcher moves forward only: queued, downloading, then an end.
    pub fn can_become(self, next: Self) -> bool {
        match self {
            Self::Queued => next != Self::Queued,
            Self::Downloading => next != Self::Queued,
            Self::Installed | Self::Failed | Self::Cancelled => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewRemoteInstall {
    #[ts(type = "number")]
    pub device_key_id: i64,
    /// The Depot game (its family id).
    pub game_id: String,
    pub drive_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RemoteInstall {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub device_key_id: i64,
    pub device_name: String,
    pub game_id: String,
    pub game_title: String,
    pub drive_id: String,
    pub drive_label: String,
    pub state: RemoteInstallState,
    #[ts(type = "number")]
    pub progress_bytes: i64,
    #[ts(type = "number")]
    pub total_bytes: i64,
    pub error: Option<String>,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number")]
    pub updated_at: i64,
}

/// What the target launcher reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RemoteInstallUpdate {
    pub state: RemoteInstallState,
    #[ts(type = "number")]
    pub progress_bytes: i64,
    #[ts(type = "number")]
    pub total_bytes: i64,
    pub error: Option<String>,
}

fn is_plain_text(text: &str, max_characters: usize) -> bool {
    !text.trim().is_empty()
        && text.chars().count() <= max_characters
        && !text.chars().any(char::is_control)
}

fn is_valid_drive_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_DRIVE_ID_CHARACTERS
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
}

/// The most adapters a launcher reports.
pub const MAX_MAC_ADDRESSES: usize = 4;
const MAC_BYTES: usize = 6;
const MAGIC_PACKET_REPEATS: usize = 16;
pub const MAGIC_PACKET_BYTES: usize = MAC_BYTES + MAC_BYTES * MAGIC_PACKET_REPEATS;

/// `aa:bb:cc:dd:ee:ff`, lowercase, not all zeros and not broadcast.
pub fn parse_mac(text: &str) -> Option<[u8; MAC_BYTES]> {
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() != MAC_BYTES {
        return None;
    }
    let mut mac = [0_u8; MAC_BYTES];
    for (byte, part) in mac.iter_mut().zip(parts) {
        let is_hex = part.len() == 2
            && part
                .chars()
                .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character));
        if !is_hex {
            return None;
        }
        *byte = u8::from_str_radix(part, 16).ok()?;
    }
    let is_usable = mac != [0; MAC_BYTES] && mac != [0xFF; MAC_BYTES];
    is_usable.then_some(mac)
}

/// Six 0xFF bytes, then the address sixteen times.
pub fn magic_packet(mac: [u8; MAC_BYTES]) -> [u8; MAGIC_PACKET_BYTES] {
    let mut packet = [0xFF_u8; MAGIC_PACKET_BYTES];
    for repeat in packet[MAC_BYTES..].as_chunks_mut::<MAC_BYTES>().0 {
        *repeat = mac;
    }
    packet
}

pub fn is_valid_device_report(report: &DeviceReport) -> bool {
    let mut ids: Vec<&str> = report
        .drives
        .iter()
        .map(|drive| drive.id.as_str())
        .collect();
    ids.sort_unstable();
    is_plain_text(&report.name, MAX_DEVICE_NAME_CHARACTERS)
        && report.drives.len() <= MAX_DRIVES
        && ids.windows(2).all(|pair| pair[0] != pair[1])
        && report.drives.iter().all(|drive| {
            is_valid_drive_id(&drive.id)
                && is_plain_text(&drive.label, MAX_DRIVE_LABEL_CHARACTERS)
                && drive.free_bytes >= 0
        })
        && report.mac_addresses.len() <= MAX_MAC_ADDRESSES
        && report
            .mac_addresses
            .iter()
            .all(|mac| parse_mac(mac).is_some())
}

pub fn is_valid_update(update: &RemoteInstallUpdate) -> bool {
    update.progress_bytes >= 0
        && update.progress_bytes <= update.total_bytes
        && update
            .error
            .as_deref()
            .is_none_or(|error| is_plain_text(error, MAX_REMOTE_ERROR_CHARACTERS))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report() -> DeviceReport {
        DeviceReport {
            name: "Living room PC".to_owned(),
            platform: DevicePlatform::Windows,
            drives: vec![DriveReport {
                id: "d1".to_owned(),
                label: "Games (D:)".to_owned(),
                free_bytes: 500,
            }],
            mac_addresses: vec!["0a:1b:2c:3d:4e:5f".to_owned()],
        }
    }

    #[test]
    fn magic_packets_repeat_the_address() {
        let mac = parse_mac("0a:1b:2c:3d:4e:5f").unwrap();
        let packet = magic_packet(mac);
        assert_eq!(&packet[..6], &[0xFF; 6]);
        assert!(packet[6..].chunks(6).all(|chunk| chunk == mac));
        assert!(parse_mac("0A:1B:2C:3D:4E:5F").is_none(), "lowercase only");
        assert!(parse_mac("00:00:00:00:00:00").is_none());
        assert!(parse_mac("ff:ff:ff:ff:ff:ff").is_none());
        assert!(parse_mac("0a:1b:2c:3d:4e").is_none());
        let mut too_many = report();
        too_many.mac_addresses = vec!["0a:1b:2c:3d:4e:5f".to_owned(); 5];
        assert!(!is_valid_device_report(&too_many));
    }

    #[test]
    fn device_reports_are_checked() {
        assert!(is_valid_device_report(&report()));
        let mut bad = report();
        bad.drives.push(bad.drives[0].clone());
        assert!(!is_valid_device_report(&bad), "drive ids are unique");
        let mut bad = report();
        bad.drives[0].id = "../d".to_owned();
        assert!(!is_valid_device_report(&bad));
        let mut bad = report();
        bad.name = "a\nb".to_owned();
        assert!(!is_valid_device_report(&bad));
    }

    #[test]
    fn installs_only_move_forward() {
        use RemoteInstallState::*;
        assert!(Queued.can_become(Downloading));
        assert!(Downloading.can_become(Installed));
        assert!(Queued.can_become(Cancelled));
        assert!(!Downloading.can_become(Queued));
        assert!(!Installed.can_become(Downloading));
        assert!(!Cancelled.can_become(Downloading));
    }

    #[test]
    fn progress_stays_within_the_total() {
        let update = |progress_bytes, total_bytes| RemoteInstallUpdate {
            state: RemoteInstallState::Downloading,
            progress_bytes,
            total_bytes,
            error: None,
        };
        assert!(is_valid_update(&update(5, 10)));
        assert!(is_valid_update(&update(10, 10)));
        assert!(!is_valid_update(&update(11, 10)));
        assert!(!is_valid_update(&update(-1, 10)));
    }
}
