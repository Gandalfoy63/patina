//! Xbox app and PC Game Pass (Windows): games installed in an `XboxGames`
//! folder (one per drive, or the folders listed in the drive's
//! `.GamingRoot`), each with `Content\MicrosoftGame.config`. Games start as
//! their Store app does, through `shell:AppsFolder\<family>!<app>`, where
//! the package family name is built from the config's identity.

use std::path::{Path, PathBuf};

use patina_core::game::Store;
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use sha2::{Digest, Sha256};

use crate::{ImportError, ImportedGame, LaunchTarget, LibrarySource};

const DEFAULT_FOLDER: &str = "XboxGames";
const GAMING_ROOT_FILE: &str = ".GamingRoot";
const GAMING_ROOT_MAGIC: &[u8] = b"RGBX";
const GAMING_ROOT_HEADER_BYTES: usize = 8;
/// Crockford's base 32, the alphabet of Windows publisher ids.
const PUBLISHER_ID_ALPHABET: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

#[derive(Debug, Clone, Default)]
pub struct XboxSource {
    /// Folders that hold Xbox games, one game per subfolder.
    roots: Vec<PathBuf>,
}

/// What a `MicrosoftGame.config` says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameConfig {
    pub identity_name: String,
    pub publisher: String,
    pub version: Option<String>,
    pub display_name: Option<String>,
    /// The `Id` of the first PC executable.
    pub app_id: Option<String>,
}

impl XboxSource {
    pub fn new(roots: Vec<PathBuf>) -> Self {
        Self { roots }
    }

    pub fn detect() -> Option<Self> {
        let roots: Vec<PathBuf> = drive_roots()
            .iter()
            .flat_map(|drive| game_roots(drive))
            .collect();
        (!roots.is_empty()).then(|| Self::new(roots))
    }

    pub fn location(&self) -> String {
        self.roots
            .iter()
            .map(|root| root.display().to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[cfg(windows)]
fn drive_roots() -> Vec<PathBuf> {
    (b'C'..=b'Z')
        .map(|letter| PathBuf::from(format!("{}:\\", char::from(letter))))
        .filter(|root| root.is_dir())
        .collect()
}

#[cfg(not(windows))]
fn drive_roots() -> Vec<PathBuf> {
    Vec::new()
}

/// The Xbox game folders on a drive: those its `.GamingRoot` names, or
/// `XboxGames`.
fn game_roots(drive: &Path) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = std::fs::read(drive.join(GAMING_ROOT_FILE))
        .map(|bytes| parse_gaming_root(&bytes))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|folder| crate::join_store_path(drive, &folder))
        .collect();
    roots.push(drive.join(DEFAULT_FOLDER));
    roots.dedup();
    roots.retain(|root| root.is_dir());
    roots
}

/// `.GamingRoot`: `RGBX`, a count, then NUL-terminated UTF-16 folders
/// relative to the drive.
pub fn parse_gaming_root(bytes: &[u8]) -> Vec<String> {
    if !bytes.starts_with(GAMING_ROOT_MAGIC) || bytes.len() < GAMING_ROOT_HEADER_BYTES {
        return Vec::new();
    }
    let units: Vec<u16> = bytes[GAMING_ROOT_HEADER_BYTES..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    units
        .split(|unit| *unit == 0)
        .filter(|folder| !folder.is_empty())
        .filter_map(|folder| String::from_utf16(folder).ok())
        .collect()
}

/// Windows' publisher id: the first 8 bytes of the SHA-256 of the UTF-16
/// publisher name, in 13 base-32 digits.
pub fn publisher_id(publisher: &str) -> String {
    let utf16: Vec<u8> = publisher
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let digest = Sha256::digest(&utf16);
    let mut value = u128::from(u64::from_be_bytes(digest[..8].try_into().expect("8 bytes")));
    // 64 bits padded to 65 make 13 groups of 5.
    value <<= 1;
    (0..13)
        .rev()
        .map(|group| {
            let index = usize::try_from((value >> (group * 5)) & 0b11111).expect("5 bits");
            char::from(PUBLISHER_ID_ALPHABET[index])
        })
        .collect()
}

fn attribute(element: &BytesStart<'_>, name: &str) -> Option<String> {
    element
        .attributes()
        .flatten()
        .find(|attribute| attribute.key.local_name().as_ref() == name)
        .and_then(|attribute| {
            attribute
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .ok()
                .map(|value| value.trim().to_owned())
        })
        .filter(|value| !value.is_empty())
}

pub fn parse_game_config(text: &str) -> Option<GameConfig> {
    let mut reader = Reader::from_str(text);
    let mut config = GameConfig::default();
    loop {
        match reader.read_event() {
            Ok(Event::Start(element) | Event::Empty(element)) => {
                match element.local_name().as_ref() {
                    "Identity" => {
                        config.identity_name = attribute(&element, "Name").unwrap_or_default();
                        config.publisher = attribute(&element, "Publisher").unwrap_or_default();
                        config.version = attribute(&element, "Version");
                    }
                    "Executable" if config.app_id.is_none() => {
                        let is_pc = attribute(&element, "TargetDeviceFamily")
                            .is_none_or(|family| family.eq_ignore_ascii_case("PC"));
                        if is_pc {
                            config.app_id = attribute(&element, "Id");
                        }
                    }
                    "ShellVisuals" => {
                        config.display_name = attribute(&element, "DefaultDisplayName")
                            .filter(|name| !name.starts_with("ms-resource:"));
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => return None,
            Ok(_) => {}
        }
    }
    (!config.identity_name.is_empty() && !config.publisher.is_empty()).then_some(config)
}

fn is_package_part(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || ".-_".contains(character))
}

fn xbox_game(folder: &Path) -> Option<ImportedGame> {
    let content = folder.join("Content");
    let text = std::fs::read_to_string(content.join("MicrosoftGame.config")).ok()?;
    let config = parse_game_config(&text)?;
    let app_id = config.app_id.clone().filter(|id| is_package_part(id))?;
    if !is_package_part(&config.identity_name) {
        return None;
    }
    let family = format!(
        "{}_{}",
        config.identity_name,
        publisher_id(&config.publisher)
    );
    let title = config
        .display_name
        .clone()
        .or_else(|| Some(folder.file_name()?.to_string_lossy().into_owned()))?;
    Some(ImportedGame {
        is_installed: true,
        install_path: Some(content),
        version: config.version,
        launch: Some(LaunchTarget::Uri(format!(
            r"shell:AppsFolder\{family}!{app_id}"
        ))),
        ..ImportedGame::pc(Store::Xbox, family, title)
    })
}

impl LibrarySource for XboxSource {
    fn store(&self) -> Store {
        Store::Xbox
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        let mut games: Vec<ImportedGame> = Vec::new();
        for root in &self.roots {
            let Ok(entries) = std::fs::read_dir(root) else {
                continue;
            };
            let mut folders: Vec<PathBuf> = entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_dir())
                .collect();
            folders.sort();
            for folder in folders {
                if let Some(game) = xbox_game(&folder)
                    && !games
                        .iter()
                        .any(|known| known.external_id == game.external_id)
                {
                    games.push(game);
                }
            }
        }
        Ok(games)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<Game configVersion="1">
  <Identity Name="Microsoft.SeaofThieves" Publisher="CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US" Version="2.130.0.0"/>
  <ExecutableList>
    <Executable Name="SoTGame.exe" Id="SoTGame" TargetDeviceFamily="PC"/>
  </ExecutableList>
  <ShellVisuals DefaultDisplayName="Sea of Thieves" PublisherDisplayName="Xbox Game Studios" Square150x150Logo="Logo.png"/>
</Game>"#;

    #[test]
    fn computes_windows_publisher_ids() {
        assert_eq!(
            publisher_id(
                "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
            ),
            "8wekyb3d8bbwe"
        );
    }

    #[test]
    fn reads_gaming_root_files() {
        let mut bytes = b"RGBX".to_vec();
        bytes.extend(2u32.to_le_bytes());
        for folder in ["XboxGames", "Games\\Xbox"] {
            bytes.extend(folder.encode_utf16().flat_map(u16::to_le_bytes));
            bytes.extend([0, 0]);
        }
        assert_eq!(parse_gaming_root(&bytes), ["XboxGames", "Games\\Xbox"]);
        assert!(parse_gaming_root(b"nope").is_empty());
    }

    #[test]
    fn lists_xbox_games() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("XboxGames");
        let content = root.join("Sea of Thieves/Content");
        std::fs::create_dir_all(&content).unwrap();
        std::fs::write(content.join("MicrosoftGame.config"), CONFIG).unwrap();
        std::fs::create_dir_all(root.join("GameSave")).unwrap();

        let games = XboxSource::new(vec![root]).scan().unwrap();
        assert_eq!(games.len(), 1, "folders without a game config are skipped");
        let game = &games[0];
        assert_eq!(game.title, "Sea of Thieves");
        assert_eq!(game.external_id, "Microsoft.SeaofThieves_8wekyb3d8bbwe");
        assert_eq!(game.install_path.as_deref(), Some(content.as_path()));
        assert_eq!(
            game.launch,
            Some(LaunchTarget::Uri(
                r"shell:AppsFolder\Microsoft.SeaofThieves_8wekyb3d8bbwe!SoTGame".to_owned()
            ))
        );
    }

    #[test]
    fn finds_game_folders_on_a_drive() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join("XboxGames")).unwrap();
        std::fs::create_dir_all(temp.path().join("Games/Xbox")).unwrap();
        let mut bytes = b"RGBX".to_vec();
        bytes.extend(1u32.to_le_bytes());
        bytes.extend("Games\\Xbox".encode_utf16().flat_map(u16::to_le_bytes));
        bytes.extend([0, 0]);
        std::fs::write(temp.path().join(".GamingRoot"), bytes).unwrap();
        assert_eq!(
            game_roots(temp.path()),
            [
                temp.path().join("Games").join("Xbox"),
                temp.path().join("XboxGames")
            ]
        );
    }
}
