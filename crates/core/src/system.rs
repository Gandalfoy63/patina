//! System files emulators need: Switch keys and firmware, PlayStation 2 BIOS.
//! Users dump them from their own consoles; Patina never fetches them from
//! third parties, only from a file the user picks or from their own Depot.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::platform::Platform;

/// The system files a platform needs before games can start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SystemFileKind {
    /// `prod.keys`, dumped by the user from their own console.
    SwitchKeys,
    /// A firmware archive of `.nca` files, dumped from the user's console.
    SwitchFirmware,
    /// A BIOS image, dumped from the user's own PlayStation 2.
    Ps2Bios,
}

/// The folder under `<storage>/<platform>/` holding system files on a Depot.
pub const SYSTEM_FOLDER: &str = "system";

impl SystemFileKind {
    pub const ALL: [Self; 3] = [Self::SwitchKeys, Self::SwitchFirmware, Self::Ps2Bios];

    pub fn platform(self) -> Platform {
        match self {
            Self::SwitchKeys | Self::SwitchFirmware => Platform::Switch,
            Self::Ps2Bios => Platform::Ps2,
        }
    }

    /// The folder name under `<storage>/<platform>/system/` on a Depot.
    pub fn folder(self) -> &'static str {
        match self {
            Self::SwitchKeys => "keys",
            Self::SwitchFirmware => "firmware",
            Self::Ps2Bios => "bios",
        }
    }

    /// The stable text stored in databases, the same as the JSON form.
    pub fn as_text(self) -> &'static str {
        match self {
            Self::SwitchKeys => "switch_keys",
            Self::SwitchFirmware => "switch_firmware",
            Self::Ps2Bios => "ps2_bios",
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_text() == text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_matches_json_and_round_trips() {
        for kind in SystemFileKind::ALL {
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(json, format!("\"{}\"", kind.as_text()));
            assert_eq!(SystemFileKind::from_text(kind.as_text()), Some(kind));
        }
        assert_eq!(SystemFileKind::from_text("game"), None);
    }

    #[test]
    fn folders_are_unique_per_platform() {
        assert_eq!(SystemFileKind::SwitchKeys.platform(), Platform::Switch);
        assert_ne!(
            SystemFileKind::SwitchKeys.folder(),
            SystemFileKind::SwitchFirmware.folder()
        );
    }
}
