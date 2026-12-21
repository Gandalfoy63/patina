//! Heroic Games Launcher: the GOG, Epic (legendary) and Amazon (nile) games
//! it knows, installed or only owned. Read from its own cache and install
//! lists, so it works offline and never touches its login files
//! (`gog_store/auth.json`, `legendaryConfig/legendary/user.json`,
//! `nile_config/nile/user.json` and `current_user.json`).
//!
//! Games are launched through Heroic (`heroic://launch`), which keeps its
//! own Wine prefix, cloud saves and Epic login.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::{ImportError, read_json};

const FLATPAK_ID: &str = "com.heroicgameslauncher.hgl";

/// A game as Heroic lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroicGame {
    pub app_name: String,
    pub title: String,
    pub install_path: Option<PathBuf>,
    pub version: Option<String>,
    pub size_bytes: Option<u64>,
}

impl HeroicGame {
    pub fn is_installed(&self) -> bool {
        self.install_path.as_ref().is_some_and(|path| path.is_dir())
    }
}

/// Which of Heroic's stores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeroicRunner {
    Gog,
    Legendary,
    Nile,
}

impl HeroicRunner {
    const fn id(self) -> &'static str {
        match self {
            Self::Gog => "gog",
            Self::Legendary => "legendary",
            Self::Nile => "nile",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Heroic {
    root: PathBuf,
}

/// `store_cache/gog_library.json` and `legendary_library.json`.
#[derive(Deserialize)]
struct LibraryCache {
    #[serde(default, alias = "library")]
    games: Vec<LibraryEntry>,
}

#[derive(Deserialize)]
struct LibraryEntry {
    app_name: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    install: LibraryInstall,
}

#[derive(Deserialize, Default)]
struct LibraryInstall {
    #[serde(default)]
    is_dlc: bool,
}

/// `gog_store/installed.json`.
#[derive(Deserialize)]
struct GogInstalled {
    #[serde(default)]
    installed: Vec<GogInstall>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GogInstall {
    app_name: Option<String>,
    #[serde(rename = "install_path")]
    install_path: String,
    #[serde(default)]
    version: Option<String>,
    #[serde(rename = "install_size_bytes", default)]
    install_size_bytes: Option<u64>,
    #[serde(rename = "is_dlc", default)]
    is_dlc: bool,
}

/// One entry of nile's `installed.json`, a list.
#[derive(Deserialize)]
struct NileInstall {
    id: String,
    path: String,
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    size: Option<u64>,
}

/// One entry of legendary's `installed.json`.
#[derive(Deserialize)]
pub(crate) struct LegendaryInstall {
    pub app_name: String,
    #[serde(default)]
    pub title: String,
    pub install_path: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub install_size: Option<u64>,
    #[serde(default)]
    pub is_dlc: bool,
}

impl Heroic {
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Heroic's settings folder, native or Flatpak.
    pub fn detect() -> Option<Self> {
        let mut candidates = Vec::new();
        if let Some(config) = dirs::config_dir() {
            candidates.push(config.join("heroic"));
        }
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(".var/app").join(FLATPAK_ID).join("config/heroic"));
        }
        candidates
            .into_iter()
            .find(|root| root.join("store_cache").is_dir() || root.join("gog_store").is_dir())
            .map(Self::at)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn launch_uri(runner: HeroicRunner, app_name: &str) -> String {
        let encoded: String = app_name
            .bytes()
            .map(|byte| {
                if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
                    char::from(byte).to_string()
                } else {
                    format!("%{byte:02X}")
                }
            })
            .collect();
        format!("heroic://launch?appName={encoded}&runner={}", runner.id())
    }

    /// GOG games: the library cache, with install details from Heroic's
    /// install list. Installed games missing from the cache are kept.
    pub fn gog_games(&self) -> Result<Vec<HeroicGame>, ImportError> {
        let library = self.library("gog_library.json")?;
        let installed: Option<GogInstalled> =
            read_json(&self.root.join("gog_store/installed.json"))?;
        let installs = installed
            .map(|installed| installed.installed)
            .unwrap_or_default()
            .into_iter()
            .filter(|install| !install.is_dlc)
            .filter_map(|install| {
                let app_name = install.app_name.clone()?;
                Some((
                    app_name,
                    HeroicGame {
                        app_name: String::new(),
                        title: String::new(),
                        install_path: Some(PathBuf::from(&install.install_path)),
                        version: install.version,
                        size_bytes: install.install_size_bytes,
                    },
                ))
            })
            .collect();
        Ok(merge(library, installs))
    }

    /// Epic games, installed through Heroic's own legendary.
    pub fn epic_games(&self) -> Result<Vec<HeroicGame>, ImportError> {
        let library = self.library("legendary_library.json")?;
        let installs = read_legendary_installs(&self.root.join("legendaryConfig/legendary"))?
            .into_iter()
            .map(|install| (install.app_name.clone(), legendary_game(install)))
            .collect();
        Ok(merge(library, installs))
    }

    /// Amazon games, installed through Heroic's own nile.
    pub fn amazon_games(&self) -> Result<Vec<HeroicGame>, ImportError> {
        let library = self.library("nile_library.json")?;
        let installed: Option<Vec<NileInstall>> =
            read_json(&self.root.join("nile_config/nile/installed.json"))?;
        let installs = installed
            .unwrap_or_default()
            .into_iter()
            .map(|install| {
                (
                    install.id,
                    HeroicGame {
                        app_name: String::new(),
                        title: String::new(),
                        install_path: Some(PathBuf::from(install.path)),
                        version: install.version,
                        size_bytes: install.size,
                    },
                )
            })
            .collect();
        Ok(merge(library, installs))
    }

    fn library(&self, file_name: &str) -> Result<Vec<HeroicGame>, ImportError> {
        let cache: Option<LibraryCache> =
            read_json(&self.root.join("store_cache").join(file_name))?;
        Ok(cache
            .map(|cache| cache.games)
            .unwrap_or_default()
            .into_iter()
            .filter(|entry| !entry.install.is_dlc && !entry.title.trim().is_empty())
            .map(|entry| HeroicGame {
                app_name: entry.app_name,
                title: entry.title.trim().to_owned(),
                install_path: None,
                version: None,
                size_bytes: None,
            })
            .collect())
    }
}

/// legendary's install list in `config`, without DLC.
pub(crate) fn read_legendary_installs(config: &Path) -> Result<Vec<LegendaryInstall>, ImportError> {
    let installed: Option<HashMap<String, LegendaryInstall>> =
        read_json(&config.join("installed.json"))?;
    let mut installs: Vec<LegendaryInstall> = installed
        .unwrap_or_default()
        .into_values()
        .filter(|install| !install.is_dlc)
        .collect();
    installs.sort_by(|left, right| left.app_name.cmp(&right.app_name));
    Ok(installs)
}

pub(crate) fn legendary_game(install: LegendaryInstall) -> HeroicGame {
    HeroicGame {
        title: install.title.trim().to_owned(),
        app_name: install.app_name,
        install_path: Some(PathBuf::from(install.install_path)),
        version: install.version,
        size_bytes: install.install_size,
    }
}

/// Library entries with their install details; installs the library does
/// not list are added with their app name as a stand-in title.
fn merge(library: Vec<HeroicGame>, mut installs: HashMap<String, HeroicGame>) -> Vec<HeroicGame> {
    let mut games: Vec<HeroicGame> = library
        .into_iter()
        .map(|mut game| {
            if let Some(install) = installs.remove(&game.app_name) {
                game.install_path = install.install_path;
                game.version = install.version;
                game.size_bytes = install.size_bytes;
            }
            game
        })
        .collect();
    let mut leftovers: Vec<(String, HeroicGame)> = installs.into_iter().collect();
    leftovers.sort_by(|left, right| left.0.cmp(&right.0));
    for (app_name, mut install) in leftovers {
        if install.title.is_empty() {
            install.title = app_name.clone();
        }
        install.app_name = app_name;
        games.push(install);
    }
    games
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/heroic");

    /// The fixture with install paths pointing at real folders.
    pub(crate) fn fixture() -> (tempfile::TempDir, Heroic) {
        let temp = tempfile::tempdir().expect("temp dir");
        let root = temp.path().join("heroic");
        let games = temp.path().join("Games");
        for folder in [
            "Heroic/Beneath a Steel Sky",
            "Heroic/Celeste",
            "Heroic/Wheels",
        ] {
            std::fs::create_dir_all(games.join(folder)).expect("game folder");
        }
        for file in [
            "store_cache/gog_library.json",
            "store_cache/legendary_library.json",
            "store_cache/nile_library.json",
            "nile_config/nile/installed.json",
            "gog_store/installed.json",
            "legendaryConfig/legendary/installed.json",
        ] {
            let text = std::fs::read_to_string(Path::new(FIXTURE).join(file)).expect("fixture");
            let text = text.replace("@GAMES@", &games.display().to_string().replace('\\', "/"));
            let target = root.join(file);
            std::fs::create_dir_all(target.parent().expect("parent")).expect("folder");
            std::fs::write(target, text).expect("write");
        }
        (temp, Heroic::at(root))
    }

    #[test]
    fn lists_gog_games_with_their_installs() {
        let (_temp, heroic) = fixture();
        let games = heroic.gog_games().unwrap();
        let titles: Vec<&str> = games.iter().map(|game| game.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Beneath a Steel Sky", "Stardew Valley"],
            "DLC is left out"
        );
        assert!(games[0].is_installed());
        assert_eq!(games[0].version.as_deref(), Some("1.0"));
        assert_eq!(games[0].size_bytes, Some(73_400_320));
        assert!(!games[1].is_installed());
    }

    #[test]
    fn lists_epic_games_with_their_installs() {
        let (_temp, heroic) = fixture();
        let games = heroic.epic_games().unwrap();
        let names: Vec<(&str, bool)> = games
            .iter()
            .map(|game| (game.app_name.as_str(), game.is_installed()))
            .collect();
        assert_eq!(names, [("Salt", true), ("Fortnite", false)]);
        assert_eq!(games[0].title, "Celeste");
        assert_eq!(games[0].size_bytes, Some(1_234_567_890));
    }

    #[test]
    fn lists_amazon_games_with_their_installs() {
        let (_temp, heroic) = fixture();
        let games = heroic.amazon_games().unwrap();
        let names: Vec<(&str, &str, bool)> = games
            .iter()
            .map(|game| {
                (
                    game.app_name.as_str(),
                    game.title.as_str(),
                    game.is_installed(),
                )
            })
            .collect();
        assert_eq!(
            names,
            [
                ("amzn1.adg.product.1111", "Wheels of Aurelia", true),
                ("amzn1.adg.product.2222", "Tales of the Neon Sea", false),
            ]
        );
        assert_eq!(games[0].size_bytes, Some(2_000_000_000));
    }

    #[test]
    fn encodes_launch_links() {
        assert_eq!(
            Heroic::launch_uri(HeroicRunner::Gog, "1207658930"),
            "heroic://launch?appName=1207658930&runner=gog"
        );
        assert_eq!(
            Heroic::launch_uri(HeroicRunner::Legendary, "a b&c"),
            "heroic://launch?appName=a%20b%26c&runner=legendary"
        );
    }

    #[test]
    fn a_missing_heroic_folder_has_no_games() {
        let temp = tempfile::tempdir().unwrap();
        let heroic = Heroic::at(temp.path());
        assert!(heroic.gog_games().unwrap().is_empty());
        assert!(heroic.epic_games().unwrap().is_empty());
    }
}
