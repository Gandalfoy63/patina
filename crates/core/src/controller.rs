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

/// Keys a binding can press, by name. Letters and digits are the US
/// layout's positions.
pub const KEY_NAMES: &[&str] = &[
    "a",
    "b",
    "c",
    "d",
    "e",
    "f",
    "g",
    "h",
    "i",
    "j",
    "k",
    "l",
    "m",
    "n",
    "o",
    "p",
    "q",
    "r",
    "s",
    "t",
    "u",
    "v",
    "w",
    "x",
    "y",
    "z",
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "f1",
    "f2",
    "f3",
    "f4",
    "f5",
    "f6",
    "f7",
    "f8",
    "f9",
    "f10",
    "f11",
    "f12",
    "escape",
    "enter",
    "space",
    "tab",
    "backspace",
    "up",
    "down",
    "left",
    "right",
    "left_shift",
    "left_ctrl",
    "left_alt",
    "page_up",
    "page_down",
    "home",
    "end",
    "insert",
    "delete",
];

pub const MAX_ACTION_SETS: usize = 4;
pub const MAX_KEYS_PER_BINDING: usize = 3;
pub const MAX_SET_NAME_CHARS: usize = 40;
pub const MIN_GYRO_SENSITIVITY: u16 = 10;
pub const MAX_GYRO_SENSITIVITY: u16 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// What a physical button does in an action set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum BindingTarget {
    /// Another button of the virtual controller.
    Button {
        button: PadButton,
    },
    /// One to three keys pressed together, such as `left_ctrl` and `s`.
    Keys {
        keys: Vec<String>,
    },
    Mouse {
        button: MouseButton,
    },
    /// Switches to another action set; `is_held` only while the button is
    /// down, like a Steam Input layer.
    ActionSet {
        set: u8,
        is_held: bool,
    },
    /// The button does nothing.
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Binding {
    pub from: PadButton,
    pub to: BindingTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GyroMode {
    #[default]
    Off,
    /// Turning the controller moves the mouse.
    Mouse,
    /// Turning the controller adds to the right stick.
    RightStick,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct GyroSettings {
    pub mode: GyroMode,
    /// Percent, `MIN_GYRO_SENSITIVITY` to `MAX_GYRO_SENSITIVITY`.
    pub sensitivity: u16,
    /// The gyro works only while this button is held; `None` always.
    pub hold: Option<PadButton>,
    pub is_inverted_y: bool,
}

impl Default for GyroSettings {
    fn default() -> Self {
        Self {
            mode: GyroMode::Off,
            sensitivity: 100,
            hold: None,
            is_inverted_y: false,
        }
    }
}

/// One set of bindings; buttons it does not bind keep their own meaning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ActionSet {
    pub name: String,
    pub bindings: Vec<Binding>,
    pub gyro: GyroSettings,
}

/// A remapping layout; the first action set is active at the start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ControllerLayout {
    pub sets: Vec<ActionSet>,
}

impl ControllerLayout {
    /// Why the layout cannot be used, or `None`.
    pub fn problem(&self) -> Option<&'static str> {
        if self.sets.is_empty() || self.sets.len() > MAX_ACTION_SETS {
            return Some("a layout has one to four action sets");
        }
        for (index, set) in self.sets.iter().enumerate() {
            if !crate::social::is_valid_text(&set.name, MAX_SET_NAME_CHARS, false)
                || set.name.trim().is_empty()
            {
                return Some("an action set needs a short name");
            }
            if !(MIN_GYRO_SENSITIVITY..=MAX_GYRO_SENSITIVITY).contains(&set.gyro.sensitivity) {
                return Some("the gyro sensitivity is out of range");
            }
            let mut seen = Vec::new();
            for binding in &set.bindings {
                if seen.contains(&binding.from) {
                    return Some("a button is bound twice in one action set");
                }
                seen.push(binding.from);
                if let Some(problem) = target_problem(&binding.to, index, self.sets.len()) {
                    return Some(problem);
                }
            }
        }
        None
    }
}

fn target_problem(
    target: &BindingTarget,
    own_set: usize,
    set_count: usize,
) -> Option<&'static str> {
    match target {
        BindingTarget::Keys { keys } => {
            let are_known = keys.iter().all(|key| KEY_NAMES.contains(&key.as_str()));
            let mut unique = keys.clone();
            unique.sort();
            unique.dedup();
            if keys.is_empty() || keys.len() > MAX_KEYS_PER_BINDING || !are_known {
                return Some("a key binding has one to three known keys");
            }
            (unique.len() != keys.len()).then_some("a key binding repeats a key")
        }
        BindingTarget::ActionSet { set, .. } => {
            let set = usize::from(*set);
            (set >= set_count || set == own_set).then_some("a binding switches to a missing set")
        }
        BindingTarget::Button { .. } | BindingTarget::Mouse { .. } | BindingTarget::Disabled => {
            None
        }
    }
}

impl Default for ControllerLayout {
    fn default() -> Self {
        Self {
            sets: vec![ActionSet {
                name: "Default".to_owned(),
                bindings: Vec::new(),
                gyro: GyroSettings::default(),
            }],
        }
    }
}

/// The kind of controller a layout was made for, from its USB vendor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ControllerFamily {
    Xbox,
    PlayStation,
    Nintendo,
    SteamDeck,
    Other,
}

const MICROSOFT_VENDOR: u16 = 0x045e;
const SONY_VENDOR: u16 = 0x054c;
const NINTENDO_VENDOR: u16 = 0x057e;
const VALVE_VENDOR: u16 = 0x28de;
const STEAM_DECK_PRODUCT: u16 = 0x1205;

impl ControllerFamily {
    pub fn from_ids(vendor: u16, product: u16) -> Self {
        match (vendor, product) {
            (VALVE_VENDOR, STEAM_DECK_PRODUCT) => Self::SteamDeck,
            (MICROSOFT_VENDOR, _) => Self::Xbox,
            (SONY_VENDOR, _) => Self::PlayStation,
            (NINTENDO_VENDOR, _) => Self::Nintendo,
            _ => Self::Other,
        }
    }
}

pub const MAX_LAYOUT_TITLE_CHARS: usize = 80;
pub const MAX_LAYOUT_NOTES_CHARS: usize = 1000;

/// `POST /api/v1/controller-layouts` and `PUT /api/v1/controller-layouts/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewSharedLayout {
    pub game_key: String,
    pub family: ControllerFamily,
    pub title: String,
    pub notes: String,
    pub layout: ControllerLayout,
}

impl NewSharedLayout {
    pub fn problem(&self) -> Option<&'static str> {
        if !crate::saves::is_valid_game_key(&self.game_key) {
            return Some("the game key is not valid");
        }
        if self.title.trim().is_empty()
            || !crate::social::is_valid_text(&self.title, MAX_LAYOUT_TITLE_CHARS, false)
        {
            return Some("the title is empty or too long");
        }
        if !crate::social::is_valid_text(&self.notes, MAX_LAYOUT_NOTES_CHARS, true) {
            return Some("the notes are too long");
        }
        self.layout.problem()
    }
}

/// A layout someone shared, as `GET /api/v1/controller-layouts` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SharedLayout {
    #[ts(type = "number")]
    pub id: i64,
    pub game_key: String,
    pub family: ControllerFamily,
    pub title: String,
    pub notes: String,
    pub layout: ControllerLayout,
    pub author_name: String,
    pub is_mine: bool,
    pub positive: u32,
    pub negative: u32,
    pub my_rating: Option<bool>,
    #[ts(type = "number")]
    pub updated_at: i64,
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

    fn set(name: &str, bindings: Vec<Binding>) -> ActionSet {
        ActionSet {
            name: name.to_owned(),
            bindings,
            gyro: GyroSettings::default(),
        }
    }

    #[test]
    fn layouts_are_checked() {
        assert_eq!(ControllerLayout::default().problem(), None);
        let keys = |keys: &[&str]| BindingTarget::Keys {
            keys: keys.iter().map(|&key| key.to_owned()).collect(),
        };
        let good = ControllerLayout {
            sets: vec![
                set(
                    "Walk",
                    vec![
                        Binding {
                            from: PadButton::Back,
                            to: keys(&["left_ctrl", "s"]),
                        },
                        Binding {
                            from: PadButton::LeftShoulder,
                            to: BindingTarget::ActionSet {
                                set: 1,
                                is_held: true,
                            },
                        },
                    ],
                ),
                set("Menu", Vec::new()),
            ],
        };
        assert_eq!(good.problem(), None);

        let mut twice = good.clone();
        twice.sets[0].bindings.push(Binding {
            from: PadButton::Back,
            to: BindingTarget::Disabled,
        });
        assert!(twice.problem().is_some());
        let mut unknown_key = good.clone();
        unknown_key.sets[0].bindings[0].to = keys(&["super"]);
        assert!(unknown_key.problem().is_some());
        let mut missing_set = good.clone();
        missing_set.sets.pop();
        assert!(missing_set.problem().is_some(), "set 1 is gone");
        let mut no_name = good;
        no_name.sets[1].name = " ".to_owned();
        assert!(no_name.problem().is_some());
    }

    #[test]
    fn families_come_from_usb_ids() {
        assert_eq!(
            ControllerFamily::from_ids(0x054c, 0x0ce6),
            ControllerFamily::PlayStation
        );
        assert_eq!(
            ControllerFamily::from_ids(0x28de, 0x1205),
            ControllerFamily::SteamDeck
        );
        assert_eq!(
            ControllerFamily::from_ids(0x1234, 0x0001),
            ControllerFamily::Other
        );
    }
}
