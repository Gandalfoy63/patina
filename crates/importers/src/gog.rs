//! GOG: games installed with GOG Galaxy (Windows), and the games Heroic
//! knows on any system, installed or only owned.
//!
//! Galaxy games are DRM-free, so they start from the primary play task of
//! their `goggame-<id>.info` file, without Galaxy running. Heroic games start
//! through Heroic, which keeps their Wine prefix and cloud saves.

use std::path::{Path, PathBuf};

use patina_core::game::{GameMetadata, Store};
use patina_core::platform::Platform;
use serde::Deserialize;

use crate::heroic::{Heroic, HeroicGame, HeroicRunner};
use crate::{
    Artwork, ImportError, ImportedGame, LaunchTarget, LibrarySource, join_store_path,
    split_arguments,
};

#[derive(Debug, Clone, Default)]
pub struct GogSource {
    /// Install folders Galaxy recorded.
    galaxy_installs: Vec<PathBuf>,
    heroic: Option<Heroic>,
}

/// What a game folder's `goggame-<id>.info` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GogGameInfo {
    pub game_id: String,
    pub name: String,
    pub play_task: Option<PlayTask>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayTask {
    pub executable: PathBuf,
    pub arguments: Vec<String>,
    pub working_directory: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InfoFile {
    game_id: String,
    #[serde(default)]
    root_game_id: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    play_tasks: Vec<InfoPlayTask>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InfoPlayTask {
    #[serde(default)]
    is_primary: bool,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    arguments: Option<String>,
    #[serde(default)]
    working_dir: Option<String>,
}

impl GogSource {
    pub fn new(galaxy_installs: Vec<PathBuf>, heroic: Option<Heroic>) -> Self {
        Self {
            galaxy_installs,
            heroic,
        }
    }

    /// Galaxy and Heroic on this computer, or `None` when neither is there.
    pub fn detect() -> Option<Self> {
        let galaxy_installs = galaxy_install_folders();
        let heroic = Heroic::detect().filter(|heroic| {
            heroic.root().join("store_cache/gog_library.json").is_file()
                || heroic.root().join("gog_store/installed.json").is_file()
        });
        if galaxy_installs.is_empty() && heroic.is_none() {
            return None;
        }
        Some(Self::new(galaxy_installs, heroic))
    }

    /// Where the games come from, for the scan report.
    pub fn location(&self) -> String {
        match (&self.heroic, self.galaxy_installs.is_empty()) {
            (Some(heroic), true) => heroic.root().display().to_string(),
            (Some(heroic), false) => format!("GOG Galaxy, {}", heroic.root().display()),
            (None, _) => "GOG Galaxy".to_owned(),
        }
    }

    fn galaxy_game(folder: &Path) -> Option<ImportedGame> {
        let info = match read_game_info(folder) {
            Ok(Some(info)) => info,
            Ok(None) => return None,
            Err(error) => {
                tracing::warn!(%error, "skipping an unreadable GOG game info file");
                return None;
            }
        };
        let launch = info.play_task.map(|task| LaunchTarget::Executable {
            path: task.executable,
            arguments: task.arguments,
            working_directory: task.working_directory,
        });
        Some(ImportedGame {
            is_installed: launch.is_some(),
            launch,
            ..gog_game(info.game_id, info.name, Some(folder.to_path_buf()))
        })
    }

    fn heroic_game(game: HeroicGame) -> ImportedGame {
        let is_installed = game.is_installed();
        let launch = is_installed
            .then(|| LaunchTarget::Uri(Heroic::launch_uri(HeroicRunner::Gog, &game.app_name)));
        ImportedGame {
            is_installed,
            launch,
            size_bytes: game.size_bytes,
            version: game.version,
            ..gog_game(
                game.app_name,
                game.title,
                game.install_path.filter(|_| is_installed),
            )
        }
    }
}

fn gog_game(game_id: String, title: String, install_path: Option<PathBuf>) -> ImportedGame {
    ImportedGame {
        store: Store::Gog,
        external_id: game_id,
        title,
        platform: Platform::Pc,
        is_installed: false,
        install_path,
        size_bytes: None,
        playtime_minutes: 0,
        last_played: None,
        launch: None,
        artwork: Artwork::default(),
        metadata: GameMetadata::default(),
        version: None,
        file_format: None,
        serial: None,
    }
}

impl LibrarySource for GogSource {
    fn store(&self) -> Store {
        Store::Gog
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        let mut games: Vec<ImportedGame> = self
            .galaxy_installs
            .iter()
            .filter_map(|folder| Self::galaxy_game(folder))
            .collect();
        if let Some(heroic) = &self.heroic {
            for game in heroic.gog_games()? {
                let game = Self::heroic_game(game);
                match games
                    .iter_mut()
                    .find(|known| known.external_id == game.external_id)
                {
                    // Owned in Heroic and installed with Galaxy: one copy.
                    Some(known) if known.is_installed || !game.is_installed => {}
                    Some(known) => *known = game,
                    None => games.push(game),
                }
            }
        }
        Ok(games)
    }
}

/// The base game's info file in `folder` (DLC have their own, naming the
/// base game as their root), or `None` when there is none.
pub fn read_game_info(folder: &Path) -> Result<Option<GogGameInfo>, ImportError> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Ok(None);
    };
    let mut info_files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("goggame-") && name.ends_with(".info"))
        })
        .collect();
    info_files.sort();
    for path in info_files {
        let Some(info) = crate::read_json::<InfoFile>(&path)? else {
            continue;
        };
        let is_base_game = info
            .root_game_id
            .as_deref()
            .is_none_or(|root| root == info.game_id);
        if !is_base_game {
            continue;
        }
        let name = if info.name.trim().is_empty() {
            folder_name(folder)
        } else {
            info.name.trim().to_owned()
        };
        return Ok(Some(GogGameInfo {
            play_task: primary_play_task(folder, &info.play_tasks),
            game_id: info.game_id,
            name,
        }));
    }
    Ok(None)
}

/// The primary file task, or the first one when none is marked primary.
fn primary_play_task(folder: &Path, tasks: &[InfoPlayTask]) -> Option<PlayTask> {
    let file_tasks: Vec<&InfoPlayTask> = tasks
        .iter()
        .filter(|task| task.kind == "FileTask" && task.path.is_some())
        .collect();
    let task = file_tasks
        .iter()
        .find(|task| task.is_primary)
        .or_else(|| file_tasks.first())?;
    let executable = join_store_path(folder, task.path.as_deref()?)?;
    let working_directory = task
        .working_dir
        .as_deref()
        .filter(|directory| !directory.trim().is_empty())
        .and_then(|directory| join_store_path(folder, directory));
    Some(PlayTask {
        executable,
        arguments: task
            .arguments
            .as_deref()
            .map(split_arguments)
            .unwrap_or_default(),
        working_directory,
    })
}

fn folder_name(folder: &Path) -> String {
    folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Galaxy records each install under `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games`.
#[cfg(windows)]
fn galaxy_install_folders() -> Vec<PathBuf> {
    const GAMES_KEY: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";
    let Ok(games) = windows_registry::LOCAL_MACHINE.open(GAMES_KEY) else {
        return Vec::new();
    };
    let Ok(ids) = games.keys() else {
        return Vec::new();
    };
    ids.filter_map(|id| games.open(&id).ok())
        .filter_map(|game| game.get_string("path").ok())
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .collect()
}

#[cfg(not(windows))]
fn galaxy_install_folders() -> Vec<PathBuf> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: &str = r#"{
        "buildId": "51830547474470466",
        "clientId": "50225266424144145",
        "gameId": "1207658695",
        "language": "English",
        "languages": ["en-US"],
        "name": "Beneath a Steel Sky",
        "playTasks": [
            {
                "category": "document",
                "name": "Manual",
                "path": "manual.pdf",
                "type": "FileTask"
            },
            {
                "arguments": "-conf \"..\\dosboxSky.conf\" -noconsole -c \"exit\"",
                "category": "game",
                "isPrimary": true,
                "languages": ["en-US"],
                "name": "Beneath a Steel Sky",
                "path": "DOSBOX\\dosbox.exe",
                "type": "FileTask",
                "workingDir": "DOSBOX"
            },
            {
                "category": "other",
                "link": "https://www.gog.com/forum",
                "name": "Forum",
                "type": "URLTask"
            }
        ],
        "rootGameId": "1207658695",
        "version": 1
    }"#;

    const DLC_INFO: &str = r#"{
        "gameId": "1300000000",
        "name": "Beneath a Steel Sky Soundtrack",
        "rootGameId": "1207658695",
        "playTasks": []
    }"#;

    #[test]
    fn reads_the_primary_play_task() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("Beneath a Steel Sky");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("goggame-1207658695.info"), INFO).unwrap();
        std::fs::write(folder.join("goggame-1300000000.info"), DLC_INFO).unwrap();

        let info = read_game_info(&folder).unwrap().unwrap();
        assert_eq!(info.game_id, "1207658695");
        assert_eq!(info.name, "Beneath a Steel Sky");
        let task = info.play_task.unwrap();
        assert_eq!(task.executable, folder.join("DOSBOX").join("dosbox.exe"));
        assert_eq!(
            task.arguments,
            ["-conf", r"..\dosboxSky.conf", "-noconsole", "-c", "exit"]
        );
        assert_eq!(task.working_directory, Some(folder.join("DOSBOX")));
    }

    #[test]
    fn a_folder_without_an_info_file_is_not_a_galaxy_game() {
        let temp = tempfile::tempdir().unwrap();
        assert_eq!(read_game_info(temp.path()).unwrap(), None);
        assert!(GogSource::galaxy_game(temp.path()).is_none());
    }

    #[test]
    fn merges_galaxy_and_heroic_games() {
        let (temp, heroic) = crate::heroic::tests::fixture();
        let galaxy = temp.path().join("Galaxy/Beneath a Steel Sky");
        std::fs::create_dir_all(&galaxy).unwrap();
        std::fs::write(galaxy.join("goggame-1207658695.info"), INFO).unwrap();

        let games = GogSource::new(vec![galaxy.clone()], Some(heroic))
            .scan()
            .unwrap();
        assert_eq!(
            games.len(),
            2,
            "the Galaxy copy and Heroic's entry are one game"
        );
        let beneath = &games[0];
        assert_eq!(beneath.install_path.as_deref(), Some(galaxy.as_path()));
        assert!(matches!(
            beneath.launch,
            Some(LaunchTarget::Executable { .. })
        ));

        let stardew = &games[1];
        assert_eq!(stardew.title, "Stardew Valley");
        assert!(!stardew.is_installed);
        assert_eq!(stardew.launch, None);
    }

    #[test]
    fn heroic_games_launch_through_heroic() {
        let (_temp, heroic) = crate::heroic::tests::fixture();
        let games = GogSource::new(Vec::new(), Some(heroic)).scan().unwrap();
        assert_eq!(
            games[0].launch,
            Some(LaunchTarget::Uri(
                "heroic://launch?appName=1207658695&runner=gog".to_owned()
            ))
        );
        assert_eq!(games[0].version.as_deref(), Some("1.0"));
    }
}
