//! Steam: installed games from the library folders, playtime from the local
//! user config, artwork from the client's cache. Works offline.
//!
//! `localconfig.vdf` also holds login tickets. Only the `Playtime` and
//! `LastPlayed` keys are read from it, and nothing from it is ever logged.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use patina_core::game::{GameMetadata, Store};
use patina_core::platform::Platform;

use crate::vdf::{self, Value};
use crate::{Artwork, ImportError, ImportedGame, LaunchTarget, LibrarySource, read_to_string};

/// `StateFlags` bit set when every file of an app is on disk.
const STATE_FULLY_INSTALLED: u64 = 4;

/// Steam tools that are installed like games but are not games.
const TOOL_APP_IDS: &[u32] = &[
    228_980, 1_070_560, 1_391_110, 1_628_350, 1_826_330, 1_161_040,
];
const TOOL_NAME_PREFIXES: &[&str] = &[
    "Legacy Steam Runtime",
    "Steam Runtime",
    "SteamVR",
    "Proton ",
    "Proton-",
    "Steam Linux Runtime",
    "Steamworks Common",
];

#[derive(Debug, Clone)]
pub struct SteamSource {
    root: PathBuf,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Playtime {
    pub minutes: u64,
    pub last_played: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AppManifest {
    app_id: u32,
    name: String,
    install_dir: String,
    state_flags: u64,
    size_on_disk: Option<u64>,
    build_id: Option<String>,
}

impl SteamSource {
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Finds the Steam installation for the current user, if there is one.
    pub fn detect() -> Option<Self> {
        candidate_roots()
            .into_iter()
            .find(|root| root.join("steamapps").join("libraryfolders.vdf").is_file())
            .map(Self::at)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The 64-bit id of the account that signed in last, for its
    /// achievements. Only ids and the `MostRecent` flag are read from
    /// `config/loginusers.vdf`; names are left alone.
    pub fn most_recent_account(&self) -> Option<String> {
        let text = read_to_string(&self.root.join("config").join("loginusers.vdf")).ok()?;
        most_recent_account_in(&text)
    }

    /// Every Steam library folder, the main one first.
    pub fn library_paths(&self) -> Result<Vec<PathBuf>, ImportError> {
        let path = self.root.join("steamapps").join("libraryfolders.vdf");
        let document = parse_file(&path)?;
        let folders = document
            .get("libraryfolders")
            .ok_or_else(|| ImportError::Parse {
                path: path.clone(),
                message: "no libraryfolders key".to_owned(),
            })?;

        let mut paths = vec![self.root.clone()];
        for (_, folder) in folders.entries() {
            let Some(folder_path) = folder.str_at("path") else {
                continue;
            };
            let folder_path = PathBuf::from(folder_path);
            if !paths.iter().any(|known| same_path(known, &folder_path)) {
                paths.push(folder_path);
            }
        }
        Ok(paths)
    }

    /// Playtime per app id, from every local Steam user. When several users
    /// played the same app, the largest value wins.
    pub fn playtime(&self) -> HashMap<u32, Playtime> {
        let mut playtime: HashMap<u32, Playtime> = HashMap::new();
        let Ok(users) = std::fs::read_dir(self.root.join("userdata")) else {
            return playtime;
        };
        for user in users.flatten() {
            let path = user.path().join("config").join("localconfig.vdf");
            let Ok(document) = parse_file(&path) else {
                continue;
            };
            let Some(apps) =
                document.get_path(&["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"])
            else {
                continue;
            };
            for (app_id, app) in apps.entries() {
                let Ok(app_id) = app_id.parse::<u32>() else {
                    continue;
                };
                let entry = playtime.entry(app_id).or_default();
                entry.minutes = entry.minutes.max(app.u64_at("Playtime").unwrap_or(0));
                let last_played = app
                    .u64_at("LastPlayed")
                    .and_then(|seconds| i64::try_from(seconds).ok());
                entry.last_played = entry
                    .last_played
                    .max(last_played.filter(|seconds| *seconds > 0));
            }
        }
        playtime
    }

    /// What Steam's cache holds for a game, installed or only owned.
    pub fn artwork(&self, app_id: u32) -> Artwork {
        let cache = self.root.join("appcache").join("librarycache");
        let app_folder = cache.join(app_id.to_string());
        let find = |file_name: &str| {
            find_in_folder(&app_folder, file_name)
                .or_else(|| existing(cache.join(format!("{app_id}_{file_name}"))))
        };
        Artwork {
            // Games released since 2024 name their cover `library_capsule.jpg`.
            cover: find("library_600x900.jpg").or_else(|| find("library_capsule.jpg")),
            hero: find("library_hero.jpg"),
            logo: find("logo.png"),
            header: find("header.jpg").or_else(|| find("library_header.jpg")),
            icon: steam_icon(&app_folder)
                .or_else(|| existing(cache.join(format!("{app_id}_icon.jpg")))),
        }
    }
}

impl LibrarySource for SteamSource {
    fn store(&self) -> Store {
        Store::Steam
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        let playtime = self.playtime();
        let mut games = Vec::new();
        for library in self.library_paths()? {
            let steamapps = library.join("steamapps");
            let Ok(entries) = std::fs::read_dir(&steamapps) else {
                tracing::warn!("a Steam library folder is missing or unreadable");
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let is_manifest = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("appmanifest_") && name.ends_with(".acf"));
                if !is_manifest {
                    continue;
                }
                let manifest = match read_app_manifest(&path) {
                    Ok(manifest) => manifest,
                    Err(error) => {
                        tracing::warn!(%error, "skipping an unreadable Steam app manifest");
                        continue;
                    }
                };
                if is_tool(&manifest)
                    || games
                        .iter()
                        .any(|game: &ImportedGame| game.external_id == manifest.app_id.to_string())
                {
                    continue;
                }
                let app_playtime = playtime.get(&manifest.app_id).copied().unwrap_or_default();
                games.push(ImportedGame {
                    store: Store::Steam,
                    external_id: manifest.app_id.to_string(),
                    title: manifest.name.clone(),
                    platform: Platform::Pc,
                    is_installed: manifest.state_flags & STATE_FULLY_INSTALLED != 0,
                    install_path: Some(steamapps.join("common").join(&manifest.install_dir)),
                    size_bytes: manifest.size_on_disk,
                    playtime_minutes: app_playtime.minutes,
                    last_played: app_playtime.last_played,
                    launch: Some(LaunchTarget::Uri(format!(
                        "steam://rungameid/{}",
                        manifest.app_id
                    ))),
                    artwork: self.artwork(manifest.app_id),
                    metadata: GameMetadata::default(),
                    version: manifest.build_id.clone(),
                    file_format: None,
                    serial: None,
                });
            }
        }
        games.sort_by_key(|game| game.title.to_lowercase());
        Ok(games)
    }
}

fn read_app_manifest(path: &Path) -> Result<AppManifest, ImportError> {
    let document = parse_file(path)?;
    let invalid = |message: &str| ImportError::Parse {
        path: path.to_owned(),
        message: message.to_owned(),
    };
    let state = document
        .get("AppState")
        .ok_or_else(|| invalid("no AppState key"))?;
    let app_id = state
        .str_at("appid")
        .and_then(|id| id.parse::<u32>().ok())
        .ok_or_else(|| invalid("no valid appid"))?;
    Ok(AppManifest {
        app_id,
        name: state.str_at("name").unwrap_or_default().trim().to_owned(),
        install_dir: state.str_at("installdir").unwrap_or_default().to_owned(),
        state_flags: state.u64_at("StateFlags").unwrap_or(0),
        size_on_disk: state.u64_at("SizeOnDisk"),
        build_id: state.str_at("buildid").map(str::to_owned),
    })
}

fn is_tool(manifest: &AppManifest) -> bool {
    manifest.name.is_empty()
        || TOOL_APP_IDS.contains(&manifest.app_id)
        || TOOL_NAME_PREFIXES
            .iter()
            .any(|prefix| manifest.name.starts_with(prefix))
        || manifest.name == "Proton Experimental"
}

fn parse_file(path: &Path) -> Result<Value, ImportError> {
    let text = read_to_string(path)?;
    vdf::parse(&text).map_err(|error| ImportError::Parse {
        path: path.to_owned(),
        message: error.to_string(),
    })
}

/// Looks for `file_name` in `folder`, then one level down: recent Steam
/// clients keep some artwork in hashed subfolders.
fn find_in_folder(folder: &Path, file_name: &str) -> Option<PathBuf> {
    if let Some(found) = existing(folder.join(file_name)) {
        return Some(found);
    }
    std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .find_map(|entry| existing(entry.path().join(file_name)))
}

/// Steam keeps a game's list icon in its cache folder under the icon's
/// SHA-1: forty hexadecimal digits, `.jpg`.
fn steam_icon(app_folder: &Path) -> Option<PathBuf> {
    const SHA1_DIGITS: usize = 40;
    std::fs::read_dir(app_folder)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            let is_jpeg = path.extension().is_some_and(|extension| extension == "jpg");
            let is_hash = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .is_some_and(|stem| {
                    stem.len() == SHA1_DIGITS
                        && stem.chars().all(|character| character.is_ascii_hexdigit())
                });
            is_jpeg && is_hash && path.is_file()
        })
}

fn existing(path: PathBuf) -> Option<PathBuf> {
    path.is_file().then_some(path)
}

fn same_path(left: &Path, right: &Path) -> bool {
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}

fn candidate_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if cfg!(windows) {
        if let Some(program_files) = std::env::var_os("ProgramFiles(x86)") {
            roots.push(PathBuf::from(program_files).join("Steam"));
        }
        roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
        roots.push(PathBuf::from(r"C:\Program Files\Steam"));
    } else if let Some(home) = dirs::home_dir() {
        roots.push(home.join(".local/share/Steam"));
        roots.push(home.join(".steam/steam"));
        roots.push(home.join(".steam/root"));
        roots.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
        roots.push(home.join("snap/steam/common/.local/share/Steam"));
    }
    roots
}

/// The id flagged `MostRecent`, else the only account.
fn most_recent_account_in(text: &str) -> Option<String> {
    let root = vdf::parse(text).ok()?;
    let users = root.get("users")?.entries();
    let is_account_id = |id: &str| id.len() == 17 && id.bytes().all(|byte| byte.is_ascii_digit());
    let recent = users
        .iter()
        .find(|(id, user)| is_account_id(id) && user.str_at("MostRecent") == Some("1"))
        .or_else(|| match users {
            [only] if is_account_id(&only.0) => Some(only),
            _ => None,
        })?;
    Some(recent.0.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/steam");

    /// Copies the fixture into a temporary folder and fills in the absolute
    /// library paths, which a committed file cannot hold.
    fn fixture() -> (tempfile::TempDir, SteamSource) {
        let temp = tempfile::tempdir().expect("temp dir");
        let root = temp.path().join("Steam");
        let second_library = temp.path().join("Games/SteamLibrary");
        copy_dir(&Path::new(FIXTURE).join("root"), &root);
        copy_dir(&Path::new(FIXTURE).join("library2"), &second_library);

        let folders = root.join("steamapps/libraryfolders.vdf");
        let text = std::fs::read_to_string(&folders)
            .expect("fixture")
            .replace("{{ROOT}}", &escape(&root))
            .replace("{{LIBRARY2}}", &escape(&second_library));
        std::fs::write(&folders, text).expect("write fixture");
        (temp, SteamSource::at(root))
    }

    fn escape(path: &Path) -> String {
        path.display().to_string().replace('\\', "\\\\")
    }

    fn copy_dir(from: &Path, to: &Path) {
        for entry in walkdir::WalkDir::new(from) {
            let entry = entry.expect("fixture entry");
            let target = to.join(entry.path().strip_prefix(from).expect("inside fixture"));
            if entry.file_type().is_dir() {
                std::fs::create_dir_all(&target).expect("create dir");
            } else {
                std::fs::copy(entry.path(), &target).expect("copy file");
            }
        }
    }

    #[test]
    fn lists_every_library_folder_once() {
        let (_temp, steam) = fixture();
        let paths = steam.library_paths().expect("library folders");
        assert_eq!(paths.len(), 2);
        assert!(paths[1].ends_with("Games/SteamLibrary"));
    }

    #[test]
    fn imports_games_and_skips_tools() {
        let (_temp, steam) = fixture();
        let games = steam.scan().expect("scan");
        let titles: Vec<&str> = games.iter().map(|game| game.title.as_str()).collect();
        assert_eq!(titles, vec!["Hades", "Portal", "Portal 2"]);
    }

    #[test]
    fn reads_install_state_size_and_launch_uri() {
        let (_temp, steam) = fixture();
        let games = steam.scan().expect("scan");
        let portal_2 = games
            .iter()
            .find(|game| game.external_id == "620")
            .expect("Portal 2");
        assert!(portal_2.is_installed);
        assert_eq!(portal_2.size_bytes, Some(12_884_901_888));
        assert_eq!(
            portal_2.launch,
            Some(LaunchTarget::Uri("steam://rungameid/620".to_owned()))
        );
        assert!(
            portal_2
                .install_path
                .as_ref()
                .expect("path")
                .ends_with("steamapps/common/Portal 2")
        );

        let portal = games
            .iter()
            .find(|game| game.external_id == "400")
            .expect("Portal");
        assert!(
            !portal.is_installed,
            "an update-required app is not fully installed"
        );
    }

    #[test]
    fn reads_playtime_and_ignores_other_keys() {
        let (_temp, steam) = fixture();
        let playtime = steam.playtime();
        assert_eq!(
            playtime[&620],
            Playtime {
                minutes: 754,
                last_played: Some(1_700_000_000)
            }
        );
        assert_eq!(playtime[&1_145_360].minutes, 2400);
        assert_eq!(playtime[&1_145_360].last_played, None);
    }

    #[test]
    fn finds_artwork_in_all_cache_layouts() {
        let (_temp, steam) = fixture();
        let games = steam.scan().expect("scan");
        let artwork = |id: &str| {
            games
                .iter()
                .find(|game| game.external_id == id)
                .expect(id)
                .artwork
                .clone()
        };

        let portal_2 = artwork("620");
        assert!(
            portal_2
                .cover
                .expect("top-level cover")
                .ends_with("620/library_600x900.jpg")
        );
        assert!(portal_2.logo.is_some());
        assert!(
            portal_2
                .icon
                .expect("hashed icon")
                .ends_with("620/0123456789abcdef0123456789abcdef01234567.jpg")
        );

        let hades = artwork("1145360");
        assert!(
            hades
                .cover
                .expect("hashed subfolder cover")
                .ends_with("library_600x900.jpg")
        );
        assert!(hades.hero.is_none());
        assert!(hades.icon.is_none(), "a subfolder is not an icon");

        let portal = artwork("400");
        assert!(
            portal
                .cover
                .expect("legacy cover")
                .ends_with("400_library_600x900.jpg")
        );
    }

    #[test]
    fn newer_games_cover_is_the_library_capsule() {
        let temp = tempfile::tempdir().expect("temp dir");
        let folder = temp
            .path()
            .join("appcache/librarycache/4704690/ac3c3c6d61e772101de5f95ac08b425e1b878ca8");
        std::fs::create_dir_all(&folder).expect("cache folder");
        std::fs::write(folder.join("library_capsule.jpg"), b"jpeg").expect("cover");
        let steam = SteamSource::at(temp.path());
        assert!(
            steam
                .artwork(4_704_690)
                .cover
                .expect("capsule cover")
                .ends_with("library_capsule.jpg")
        );
        assert!(steam.artwork(1).cover.is_none());
    }

    #[test]
    fn a_missing_root_is_an_error_not_a_panic() {
        let steam = SteamSource::at("/nonexistent/steam");
        assert!(matches!(steam.scan(), Err(ImportError::Io { .. })));
        assert!(steam.playtime().is_empty());
    }

    #[test]
    fn finds_the_most_recent_account() {
        let text = r#""users"
{
    "76561197960287930"
    {
        "AccountName"   "first"
        "MostRecent"    "0"
    }
    "76561197960287931"
    {
        "AccountName"   "second"
        "MostRecent"    "1"
    }
}"#;
        assert_eq!(
            most_recent_account_in(text).as_deref(),
            Some("76561197960287931")
        );
        let single = "\"users\" { \"76561197960287930\" { \"MostRecent\" \"0\" } }";
        assert_eq!(
            most_recent_account_in(single).as_deref(),
            Some("76561197960287930")
        );
        assert_eq!(
            most_recent_account_in("\"users\" { \"../x\" { \"MostRecent\" \"1\" } }"),
            None
        );
    }
}
