//! Display filters for emulated games (section 8.16): one look per
//! platform, through each emulator's shader support, with a per-game
//! switch.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::platform::Platform;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum DisplayPreset {
    /// The emulator's own setting stays.
    #[default]
    None,
    /// Crisp pixels at any size.
    Sharp,
    /// Scanlines and a curved tube.
    Crt,
    /// The pixel grid of a handheld screen.
    HandheldLcd,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct DisplayFilter {
    pub preset: DisplayPreset,
    /// A bezel: the television or the handheld around the picture.
    pub has_frame: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlatformDisplayFilter {
    pub platform: Platform,
    pub filter: DisplayFilter,
}

/// The filter set for `platform`, or none.
pub fn filter_for(filters: &[PlatformDisplayFilter], platform: Platform) -> DisplayFilter {
    filters
        .iter()
        .find(|entry| entry.platform == platform)
        .map(|entry| entry.filter)
        .unwrap_or_default()
}
