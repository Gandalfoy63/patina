//! Library sources. Each store or folder type implements [`LibrarySource`].
//!
//! Scans read files synchronously: callers on an async runtime run them in
//! `spawn_blocking`.

pub mod archive;
pub mod dat;
pub mod epic;
pub mod gog;
pub mod hashing;
pub mod heroic;
pub mod itch;
pub mod library_folder;
pub mod rom_detect;
pub mod rom_folder;
pub mod steam;
pub mod vdf;

use std::path::PathBuf;

use patina_core::game::{GameMetadata, Store};
use patina_core::platform::Platform;

/// A game as a source reports it, before it is merged into the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedGame {
    pub store: Store,
    /// The id inside the store: a Steam app id, a manifest id for folders.
    pub external_id: String,
    pub title: String,
    pub platform: Platform,
    pub is_installed: bool,
    pub install_path: Option<PathBuf>,
    pub size_bytes: Option<u64>,
    pub playtime_minutes: u64,
    /// Unix seconds.
    pub last_played: Option<i64>,
    pub launch: Option<LaunchTarget>,
    pub artwork: Artwork,
    pub metadata: GameMetadata,
    pub version: Option<String>,
    /// For ROMs and disc images: the file extension (`iso`, `nsp`).
    pub file_format: Option<String>,
    /// A disc serial (`SLUS-20312`) or Switch title id, when known.
    pub serial: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchTarget {
    /// Opened with the OS handler, for example `steam://rungameid/620`.
    Uri(String),
    Executable {
        path: PathBuf,
        arguments: Vec<String>,
        working_directory: Option<PathBuf>,
    },
    /// A ROM or disc image, launched through the platform's emulator.
    Rom { path: PathBuf },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Artwork {
    pub cover: Option<PathBuf>,
    pub hero: Option<PathBuf>,
    pub logo: Option<PathBuf>,
    pub header: Option<PathBuf>,
}

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("{0:?} is not installed on this computer")]
    NotFound(Store),
    #[error("could not read {path}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("could not parse {path}: {message}")]
    Parse { path: PathBuf, message: String },
}

pub trait LibrarySource {
    fn store(&self) -> Store;
    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError>;
}

/// The first `name` in a PATH folder (`name.exe` on Windows).
pub fn find_on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let file_name = if cfg!(windows) && !name.ends_with(".exe") {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    std::env::split_paths(&path)
        .map(|folder| folder.join(&file_name))
        .find(|candidate| candidate.is_file())
}

/// The link that opens a store's own app on a game the user owns but has
/// not installed: Steam, Heroic (GOG and Epic) or the itch app. `None` for
/// stores without one.
pub fn store_install_uri(store: Store, external_id: &str) -> Option<String> {
    let is_safe_id = !external_id.is_empty()
        && external_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_.".contains(character));
    if !is_safe_id {
        return None;
    }
    match store {
        Store::Steam => Some(format!("steam://install/{external_id}")),
        // Heroic offers to install a game it is asked to launch.
        Store::Gog => Some(heroic::Heroic::launch_uri(
            heroic::HeroicRunner::Gog,
            external_id,
        )),
        Store::Epic => Some(heroic::Heroic::launch_uri(
            heroic::HeroicRunner::Legendary,
            external_id,
        )),
        Store::Itch => Some(format!("itch://games/{external_id}")),
        _ => None,
    }
}

/// Reads a JSON file, or `None` when it does not exist.
fn read_json<T: serde::de::DeserializeOwned>(
    path: &std::path::Path,
) -> Result<Option<T>, ImportError> {
    if !path.is_file() {
        return Ok(None);
    }
    let text = read_to_string(path)?;
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| ImportError::Parse {
            path: path.to_owned(),
            message: error.to_string(),
        })
}

/// A relative path from a store file (`DOSBOX\\dosbox.exe`), under `root`.
/// `None` when it climbs out of `root` or is absolute.
fn join_store_path(root: &std::path::Path, relative: &str) -> Option<PathBuf> {
    let mut path = root.to_path_buf();
    for part in relative.split(['\\', '/']) {
        match part {
            "" | "." => {}
            ".." => return None,
            part if part.contains(':') => return None,
            part => path.push(part),
        }
    }
    (path != root).then_some(path)
}

/// Splits a command line the way stores write them: spaces separate,
/// double quotes group.
fn split_arguments(text: &str) -> Vec<String> {
    let mut arguments = Vec::new();
    let mut current = String::new();
    let mut is_quoted = false;
    let mut has_argument = false;
    for character in text.chars() {
        match character {
            '"' => {
                is_quoted = !is_quoted;
                has_argument = true;
            }
            character if character.is_whitespace() && !is_quoted => {
                if has_argument {
                    arguments.push(std::mem::take(&mut current));
                    has_argument = false;
                }
            }
            character => {
                current.push(character);
                has_argument = true;
            }
        }
    }
    if has_argument {
        arguments.push(current);
    }
    arguments
}

fn read_to_string(path: &std::path::Path) -> Result<String, ImportError> {
    std::fs::read_to_string(path).map_err(|source| ImportError::Io {
        path: path.to_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_the_store_app_to_install() {
        assert_eq!(
            store_install_uri(Store::Steam, "620").as_deref(),
            Some("steam://install/620")
        );
        assert_eq!(
            store_install_uri(Store::Epic, "Salt").as_deref(),
            Some("heroic://launch?appName=Salt&runner=legendary")
        );
        assert_eq!(
            store_install_uri(Store::Itch, "1").as_deref(),
            Some("itch://games/1")
        );
        assert_eq!(store_install_uri(Store::Manual, "x"), None);
        assert_eq!(store_install_uri(Store::Steam, "620/../uninstall"), None);
    }

    #[test]
    fn splits_store_command_lines() {
        assert_eq!(
            split_arguments(r#"-conf "..\dosbox game.conf"  -noconsole"#),
            vec!["-conf", r"..\dosbox game.conf", "-noconsole"]
        );
        assert_eq!(split_arguments(r#"-a "" -b"#), vec!["-a", "", "-b"]);
        assert!(split_arguments("   ").is_empty());
    }

    #[test]
    fn keeps_store_paths_inside_the_game_folder() {
        let root = std::path::Path::new("/games/Beneath");
        assert_eq!(
            join_store_path(root, r"DOSBOX\dosbox.exe"),
            Some(root.join("DOSBOX").join("dosbox.exe"))
        );
        assert_eq!(join_store_path(root, r"..\other.exe"), None);
        assert_eq!(join_store_path(root, r"C:\Windows\notepad.exe"), None);
        assert_eq!(join_store_path(root, ""), None);
    }
}
