//! Epic Games: games installed with the Epic Games Launcher (Windows), with
//! legendary on its own, and the games Heroic knows, installed or owned.
//!
//! Epic games check the store login when they start, so they always start
//! through the launcher that installed them: the Epic launcher's link,
//! `legendary launch`, or Heroic.

use std::path::{Path, PathBuf};

use patina_core::game::{GameMetadata, Store};
use patina_core::platform::Platform;
use serde::Deserialize;

use crate::heroic::{self, Heroic, HeroicGame, HeroicRunner};
use crate::{Artwork, ImportError, ImportedGame, LaunchTarget, LibrarySource, find_on_path};

/// Epic launcher categories for something that is not a game.
const NON_GAME_CATEGORIES: &[&str] = &["engines", "plugins", "digitalextras", "addons"];

#[derive(Debug, Clone, Default)]
pub struct EpicSource {
    /// The Epic Games Launcher's `Data\Manifests` folder.
    manifests: Option<PathBuf>,
    /// A standalone legendary's settings folder.
    legendary: Option<PathBuf>,
    heroic: Option<Heroic>,
}

/// An Epic Games Launcher `.item` manifest.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct LauncherManifest {
    display_name: String,
    install_location: String,
    app_name: String,
    #[serde(default)]
    catalog_namespace: String,
    #[serde(default)]
    catalog_item_id: String,
    #[serde(default)]
    main_game_app_name: Option<String>,
    #[serde(default)]
    app_version_string: Option<String>,
    #[serde(default)]
    install_size: Option<u64>,
    #[serde(default, rename = "bIsIncompleteInstall")]
    is_incomplete_install: bool,
    #[serde(default)]
    app_categories: Vec<String>,
}

impl EpicSource {
    pub fn new(
        manifests: Option<PathBuf>,
        legendary: Option<PathBuf>,
        heroic: Option<Heroic>,
    ) -> Self {
        Self {
            manifests,
            legendary,
            heroic,
        }
    }

    /// The Epic launcher, legendary and Heroic on this computer, or `None`
    /// when none of them is there.
    pub fn detect() -> Option<Self> {
        let manifests = std::env::var_os("ProgramData")
            .map(|data| PathBuf::from(data).join(r"Epic\EpicGamesLauncher\Data\Manifests"))
            .filter(|folder| cfg!(windows) && folder.is_dir());
        let legendary = dirs::config_dir()
            .map(|config| config.join("legendary"))
            .filter(|folder| folder.join("installed.json").is_file());
        let heroic = Heroic::detect().filter(|heroic| {
            heroic
                .root()
                .join("store_cache/legendary_library.json")
                .is_file()
                || heroic
                    .root()
                    .join("legendaryConfig/legendary/installed.json")
                    .is_file()
        });
        if manifests.is_none() && legendary.is_none() && heroic.is_none() {
            return None;
        }
        Some(Self::new(manifests, legendary, heroic))
    }

    pub fn location(&self) -> String {
        [
            self.manifests
                .as_ref()
                .map(|_| "Epic Games Launcher".to_owned()),
            self.legendary
                .as_ref()
                .map(|folder| folder.display().to_string()),
            self.heroic
                .as_ref()
                .map(|heroic| heroic.root().display().to_string()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
    }

    fn launcher_games(folder: &Path) -> Vec<ImportedGame> {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return Vec::new();
        };
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "item")
            })
            .collect();
        paths.sort();
        paths
            .iter()
            .filter_map(|path| match crate::read_json::<LauncherManifest>(path) {
                Ok(manifest) => manifest,
                Err(error) => {
                    tracing::warn!(%error, "skipping an unreadable Epic manifest");
                    None
                }
            })
            .filter_map(launcher_game)
            .collect()
    }

    fn legendary_games(folder: &Path) -> Result<Vec<ImportedGame>, ImportError> {
        let legendary = find_on_path("legendary");
        Ok(heroic::read_legendary_installs(folder)?
            .into_iter()
            .map(|install| {
                let game = heroic::legendary_game(install);
                let is_installed = game.is_installed();
                let launch = legendary
                    .as_ref()
                    .filter(|_| is_installed)
                    .map(|legendary| LaunchTarget::Executable {
                        path: legendary.clone(),
                        arguments: vec!["launch".to_owned(), game.app_name.clone()],
                        working_directory: None,
                    });
                from_heroic_game(game, launch)
            })
            .collect())
    }
}

fn launcher_game(manifest: LauncherManifest) -> Option<ImportedGame> {
    let is_addon = manifest
        .main_game_app_name
        .as_deref()
        .is_some_and(|main| !main.is_empty() && main != manifest.app_name);
    let is_not_a_game = manifest
        .app_categories
        .iter()
        .any(|category| NON_GAME_CATEGORIES.contains(&category.as_str()));
    if is_addon || is_not_a_game || manifest.display_name.trim().is_empty() {
        return None;
    }
    let install_path = PathBuf::from(&manifest.install_location);
    let is_installed = !manifest.is_incomplete_install && install_path.is_dir();
    let launch = is_installed.then(|| {
        LaunchTarget::Uri(format!(
            "com.epicgames.launcher://apps/{}%3A{}%3A{}?action=launch&silent=true",
            manifest.catalog_namespace, manifest.catalog_item_id, manifest.app_name
        ))
    });
    Some(ImportedGame {
        is_installed,
        install_path: Some(install_path),
        size_bytes: manifest.install_size,
        version: manifest.app_version_string,
        launch,
        ..epic_game(manifest.app_name, manifest.display_name.trim().to_owned())
    })
}

fn from_heroic_game(game: HeroicGame, launch: Option<LaunchTarget>) -> ImportedGame {
    let is_installed = game.is_installed();
    ImportedGame {
        is_installed,
        launch: launch.filter(|_| is_installed),
        size_bytes: game.size_bytes,
        version: game.version,
        install_path: game.install_path.filter(|_| is_installed),
        ..epic_game(game.app_name, game.title)
    }
}

fn epic_game(app_name: String, title: String) -> ImportedGame {
    ImportedGame {
        store: Store::Epic,
        external_id: app_name,
        title,
        platform: Platform::Pc,
        is_installed: false,
        install_path: None,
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

/// Adds `game` unless an installed copy is already listed.
fn add(games: &mut Vec<ImportedGame>, game: ImportedGame) {
    match games
        .iter_mut()
        .find(|known| known.external_id == game.external_id)
    {
        Some(known) if known.is_installed || !game.is_installed => {}
        Some(known) => *known = game,
        None => games.push(game),
    }
}

impl LibrarySource for EpicSource {
    fn store(&self) -> Store {
        Store::Epic
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        let mut games = Vec::new();
        if let Some(folder) = &self.manifests {
            for game in Self::launcher_games(folder) {
                add(&mut games, game);
            }
        }
        if let Some(folder) = &self.legendary {
            for game in Self::legendary_games(folder)? {
                add(&mut games, game);
            }
        }
        if let Some(heroic) = &self.heroic {
            for game in heroic.epic_games()? {
                let launch =
                    LaunchTarget::Uri(Heroic::launch_uri(HeroicRunner::Legendary, &game.app_name));
                add(&mut games, from_heroic_game(game, Some(launch)));
            }
        }
        Ok(games)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(app_name: &str, main: &str, categories: &str, location: &Path) -> String {
        format!(
            r#"{{
                "FormatVersion": 0,
                "bIsIncompleteInstall": false,
                "LaunchCommand": "",
                "LaunchExecutable": "Game.exe",
                "ManifestLocation": "C:\\ProgramData\\Epic\\EpicGamesLauncher\\Data\\Manifests",
                "bIsApplication": true,
                "bIsExecutable": true,
                "bIsManaged": false,
                "bNeedsValidation": false,
                "bRequiresAuth": true,
                "bCanRunOffline": false,
                "AppName": "{app_name}",
                "BaseURLs": [],
                "BuildLabel": "Live",
                "CatalogItemId": "4fd1a5b6c6b44a56b3d1e9a2f0c4d8e7",
                "CatalogNamespace": "d5241c76f178492ea1540fce45616757",
                "AppCategories": [{categories}],
                "ChunkDbs": [],
                "CompatibleApps": [],
                "DisplayName": "Hades",
                "InstallationGuid": "0123456789ABCDEF0123456789ABCDEF",
                "InstallLocation": "{}",
                "InstallSessionId": "",
                "InstallTags": [],
                "InstallComponents": [],
                "HostInstallationGuid": "00000000000000000000000000000000",
                "PrereqIds": [],
                "StagingLocation": "",
                "TechnicalType": "games,applications",
                "VaultThumbnailUrl": "",
                "VaultTitleText": "",
                "InstallSize": 15032385536,
                "MainWindowProcessName": "",
                "ProcessNames": [],
                "BackgroundProcessNames": [],
                "MandatoryAppFolderName": "Hades",
                "OwnershipToken": "false",
                "AppVersionString": "1.38290.0",
                "MainGameCatalogNamespace": "d5241c76f178492ea1540fce45616757",
                "MainGameCatalogItemId": "4fd1a5b6c6b44a56b3d1e9a2f0c4d8e7",
                "MainGameAppName": "{main}"
            }}"#,
            location.display().to_string().replace('\\', "\\\\")
        )
    }

    #[test]
    fn reads_epic_launcher_manifests() {
        let temp = tempfile::tempdir().unwrap();
        let manifests = temp.path().join("Manifests");
        let game = temp.path().join("Epic Games/Hades");
        std::fs::create_dir_all(&manifests).unwrap();
        std::fs::create_dir_all(&game).unwrap();
        let categories = r#""public", "games", "applications""#;
        std::fs::write(
            manifests.join("A1.item"),
            manifest("Min", "Min", categories, &game),
        )
        .unwrap();
        std::fs::write(
            manifests.join("B2.item"),
            manifest("MinSoundtrack", "Min", r#""addons""#, &game),
        )
        .unwrap();
        std::fs::write(
            manifests.join("C3.item"),
            manifest("UE_5.4", "UE_5.4", r#""engines""#, &game),
        )
        .unwrap();
        std::fs::write(manifests.join("broken.item"), "{").unwrap();

        let games = EpicSource::new(Some(manifests), None, None).scan().unwrap();
        assert_eq!(
            games.len(),
            1,
            "add-ons, engines and broken manifests are skipped"
        );
        let hades = &games[0];
        assert_eq!(hades.title, "Hades");
        assert_eq!(hades.external_id, "Min");
        assert!(hades.is_installed);
        assert_eq!(hades.size_bytes, Some(15_032_385_536));
        assert_eq!(hades.version.as_deref(), Some("1.38290.0"));
        assert_eq!(
            hades.launch,
            Some(LaunchTarget::Uri(
                "com.epicgames.launcher://apps/d5241c76f178492ea1540fce45616757%3A4fd1a5b6c6b44a56b3d1e9a2f0c4d8e7%3AMin?action=launch&silent=true"
                    .to_owned()
            ))
        );
    }

    #[test]
    fn heroic_epic_games_launch_through_heroic() {
        let (_temp, heroic) = crate::heroic::tests::fixture();
        let games = EpicSource::new(None, None, Some(heroic)).scan().unwrap();
        assert_eq!(games.len(), 2);
        assert_eq!(
            games[0].launch,
            Some(LaunchTarget::Uri(
                "heroic://launch?appName=Salt&runner=legendary".to_owned()
            ))
        );
        assert!(!games[1].is_installed);
        assert_eq!(games[1].launch, None);
    }

    #[test]
    fn standalone_legendary_games_are_listed() {
        let (temp, _heroic) = crate::heroic::tests::fixture();
        let config = temp.path().join("heroic/legendaryConfig/legendary");
        let games = EpicSource::new(None, Some(config), None).scan().unwrap();
        assert_eq!(games.len(), 1, "DLC is left out");
        assert_eq!(games[0].title, "Celeste");
        assert!(games[0].is_installed);
    }
}
