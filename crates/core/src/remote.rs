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
        }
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
