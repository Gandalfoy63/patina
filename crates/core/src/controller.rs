//! Controller buttons and the hotkey combos Patina gives emulators
//! (section 8.14). Buttons are named by position, as the SDL game
//! controller database does, so a combo means the same on every pad.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum PadButton {
    /// A on Xbox, Cross on PlayStation, B on Nintendo.
    South,
    East,
    West,
    North,
    /// Select, View or Share.
    Back,
    /// The Home button.
    Guide,
    Start,
    LeftStick,
    RightStick,
    LeftShoulder,
    RightShoulder,
    LeftTrigger,
    RightTrigger,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
}

impl PadButton {
    pub const ALL: [Self; 17] = [
        Self::South,
        Self::East,
        Self::West,
        Self::North,
        Self::Back,
        Self::Guide,
        Self::Start,
        Self::LeftStick,
        Self::RightStick,
        Self::LeftShoulder,
        Self::RightShoulder,
        Self::LeftTrigger,
        Self::RightTrigger,
        Self::DpadUp,
        Self::DpadDown,
        Self::DpadLeft,
        Self::DpadRight,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ComboAction {
    /// Held for a second: Patina closes the emulator.
    Quit,
    SaveState,
    LoadState,
    Screenshot,
}

/// Buttons pressed together for each action; an empty list turns it off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct HotkeyCombos {
    pub quit: Vec<PadButton>,
    pub save_state: Vec<PadButton>,
    pub load_state: Vec<PadButton>,
    pub screenshot: Vec<PadButton>,
}

/// Fewer would fire during normal play, more cannot be pressed at once.
pub const MIN_COMBO_BUTTONS: usize = 2;
pub const MAX_COMBO_BUTTONS: usize = 4;

impl Default for HotkeyCombos {
    /// Select+Start quits, Select+R1 saves, Select+L1 loads, Select+Y takes
    /// a screenshot.
    fn default() -> Self {
        Self {
            quit: vec![PadButton::Back, PadButton::Start],
            save_state: vec![PadButton::Back, PadButton::RightShoulder],
            load_state: vec![PadButton::Back, PadButton::LeftShoulder],
            screenshot: vec![PadButton::Back, PadButton::North],
        }
    }
}

impl HotkeyCombos {
    pub fn entries(&self) -> [(ComboAction, &[PadButton]); 4] {
        [
            (ComboAction::Quit, &self.quit),
            (ComboAction::SaveState, &self.save_state),
            (ComboAction::LoadState, &self.load_state),
            (ComboAction::Screenshot, &self.screenshot),
        ]
    }

    /// Why the combos cannot be saved, or `None`.
    pub fn problem(&self) -> Option<&'static str> {
        let entries = self.entries();
        for (_, buttons) in &entries {
            if buttons.is_empty() {
                continue;
            }
            if !(MIN_COMBO_BUTTONS..=MAX_COMBO_BUTTONS).contains(&buttons.len()) {
                return Some("a combo needs two to four buttons");
            }
            let mut sorted = buttons.to_vec();
            sorted.sort();
            sorted.dedup();
            if sorted.len() != buttons.len() {
                return Some("a combo repeats a button");
            }
        }
        for (index, (_, first)) in entries.iter().enumerate() {
            for (_, second) in &entries[index + 1..] {
                if first.is_empty() || second.is_empty() {
                    continue;
                }
                // Pressing one combo would also press the other.
                let is_inside = |small: &[PadButton], big: &[PadButton]| {
                    small.iter().all(|button| big.contains(button))
                };
                if is_inside(first, second) || is_inside(second, first) {
                    return Some("one combo is part of another");
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert_eq!(HotkeyCombos::default().problem(), None);
    }

    #[test]
    fn combos_are_checked() {
        let one = HotkeyCombos {
            quit: vec![PadButton::Start],
            ..HotkeyCombos::default()
        };
        assert!(one.problem().is_some());
        let repeated = HotkeyCombos {
            quit: vec![PadButton::Start, PadButton::Start],
            ..HotkeyCombos::default()
        };
        assert!(repeated.problem().is_some());
        let nested = HotkeyCombos {
            save_state: vec![PadButton::Back, PadButton::Start, PadButton::RightShoulder],
            ..HotkeyCombos::default()
        };
        assert!(nested.problem().is_some(), "Select+Start is inside it");
        let off = HotkeyCombos {
            screenshot: Vec::new(),
            ..HotkeyCombos::default()
        };
        assert_eq!(off.problem(), None);
    }
}
