//! Where emulators keep a game's saves, as rules on the emulator's data
//! folder, so console saves back up and restore like PC ones.

use crate::manifest::{FileRule, ManifestGame};

const SWITCH_TITLE_ID_LENGTH: usize = 16;
const MAX_SERIAL_LENGTH: usize = 16;

/// The save rules of a game in `emulator_id`, from its title id (Switch)
/// or disc serial (PlayStation 2). `None` when the emulator's saves are
/// not known or the id is not valid.
pub fn game_rules(emulator_id: &str, title: &str, game_id: &str) -> Option<ManifestGame> {
    let paths = match emulator_id {
        // One folder per title and account, under the default save space.
        "eden" | "citron" => {
            if !is_switch_title_id(game_id) {
                return None;
            }
            vec![format!(
                "<emulatorData>/nand/user/save/0000000000000000/*/{}",
                any_case(game_id)
            )]
        }
        // Memory cards are shared by every game, so a game's snapshot holds
        // them all; its save states are its own, named by serial.
        "pcsx2" => {
            if !is_ps2_serial(game_id) {
                return None;
            }
            vec![
                "<emulatorData>/memcards".to_owned(),
                format!("<emulatorData>/sstates/{} (*).*", any_case(game_id)),
            ]
        }
        _ => return None,
    };
    Some(ManifestGame {
        name: title.to_owned(),
        files: paths
            .into_iter()
            .map(|path| FileRule {
                path,
                is_save: true,
                is_config: false,
                when: Vec::new(),
            })
            .collect(),
    })
}

fn is_switch_title_id(value: &str) -> bool {
    value.len() == SWITCH_TITLE_ID_LENGTH
        && value.chars().all(|character| character.is_ascii_hexdigit())
}

/// `SLUS-20312`, `SCES_503.61`: letters, digits, `-`, `_` and `.`.
fn is_ps2_serial(value: &str) -> bool {
    (1..=MAX_SERIAL_LENGTH).contains(&value.len())
        && value.chars().any(|character| character.is_ascii_digit())
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

/// A glob that matches `value` in any letter case. `value` holds only
/// letters, digits and `-_.`, none of which glob treats specially.
fn any_case(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphabetic() {
                format!(
                    "[{}{}]",
                    character.to_ascii_lowercase(),
                    character.to_ascii_uppercase()
                )
            } else {
                character.to_string()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Os;
    use crate::resolve::SaveContext;
    use std::path::Path;

    fn context(emulator_data: &Path) -> SaveContext {
        SaveContext {
            os: Os::Linux,
            store: None,
            install_dir: None,
            home: emulator_data.to_path_buf(),
            xdg_data: None,
            xdg_config: None,
            windows: None,
            user_name: "player".to_owned(),
            emulator_data: Some(emulator_data.to_path_buf()),
        }
    }

    fn write(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "save").unwrap();
    }

    #[test]
    fn finds_a_switch_game_saves_in_any_letter_case() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path();
        let user = "nand/user/save/0000000000000000/1A2B3C4D5E6F70811A2B3C4D5E6F7081";
        write(&data.join(user).join("01007EF00011E000/game.sav"));
        write(&data.join(user).join("0100000000010000/other.sav"));

        let rules = game_rules("eden", "Zelda", "01007ef00011e000").unwrap();
        let files = context(data).find_files(&rules).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(
            files[0].portable,
            format!("<emulatorData>/{user}/01007EF00011E000/game.sav")
        );
    }

    #[test]
    fn a_ps2_game_takes_the_memory_cards_and_only_its_states() {
        let temp = tempfile::tempdir().unwrap();
        let data = temp.path();
        write(&data.join("memcards/Mcd001.ps2"));
        write(&data.join("sstates/SLUS-20312 (A1B2C3D4).00.p2s"));
        write(&data.join("sstates/SLUS-20946 (0F0E0D0C).00.p2s"));

        let rules = game_rules("pcsx2", "Kingdom Hearts", "SLUS-20312").unwrap();
        let portable: Vec<String> = context(data)
            .find_files(&rules)
            .unwrap()
            .into_iter()
            .map(|file| file.portable)
            .collect();
        assert_eq!(
            portable,
            [
                "<emulatorData>/memcards/Mcd001.ps2",
                "<emulatorData>/sstates/SLUS-20312 (A1B2C3D4).00.p2s",
            ]
        );
    }

    #[test]
    fn refuses_ids_that_could_reach_other_folders() {
        assert!(game_rules("eden", "x", "../../../etc").is_none());
        assert!(game_rules("eden", "x", "0100*").is_none());
        assert!(game_rules("pcsx2", "x", "SLUS/../x").is_none());
        assert!(game_rules("pcsx2", "x", "*").is_none());
        assert!(game_rules("ryubing", "x", "01007EF00011E000").is_none());
    }
}
