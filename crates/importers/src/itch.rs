//! itch.io: games installed with the itch app, and the ones bought with the
//! account it is signed in to, read from its local database (`butler.db`)
//! opened read-only. Installed games start through the app
//! (`itch://caves/<id>/launch`), which knows each game's launch file and
//! sandbox settings.

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use patina_core::game::{GameMetadata, Store};
use patina_core::platform::Platform;
use rusqlite::{Connection, OpenFlags};

use crate::{Artwork, ImportError, ImportedGame, LaunchTarget, LibrarySource};

/// How long to wait when the itch app is writing to its database.
const BUSY_TIMEOUT: Duration = Duration::from_secs(2);
/// itch.io classifications that are games; tools, soundtracks, assets,
/// comics and books are left out.
const GAME_CLASSIFICATIONS: &[&str] = &["game", "game_mod"];
const FLATPAK_ID: &str = "io.itch.itch";
const SECONDS_PER_MINUTE: i64 = 60;

#[derive(Debug, Clone)]
pub struct ItchSource {
    database: PathBuf,
}

impl ItchSource {
    pub fn at(database: impl Into<PathBuf>) -> Self {
        Self {
            database: database.into(),
        }
    }

    pub fn detect() -> Option<Self> {
        let mut candidates = Vec::new();
        if let Some(config) = dirs::config_dir() {
            candidates.push(config.join("itch"));
        }
        if let Some(home) = dirs::home_dir() {
            candidates.push(home.join(".var/app").join(FLATPAK_ID).join("config/itch"));
        }
        candidates
            .into_iter()
            .map(|folder| folder.join("db").join("butler.db"))
            .find(|database| database.is_file())
            .map(Self::at)
    }

    pub fn location(&self) -> String {
        self.database.display().to_string()
    }

    fn open(&self) -> Result<Connection, ImportError> {
        let parse_error = |error: rusqlite::Error| ImportError::Parse {
            path: self.database.clone(),
            message: error.to_string(),
        };
        let connection = Connection::open_with_flags(
            &self.database,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(parse_error)?;
        connection.busy_timeout(BUSY_TIMEOUT).map_err(parse_error)?;
        Ok(connection)
    }

    fn installed(&self, connection: &Connection) -> rusqlite::Result<Vec<ImportedGame>> {
        let mut statement = connection.prepare(
            "SELECT c.id, c.game_id, g.title, g.classification, c.seconds_run, c.last_touched_at,
                    c.installed_size, c.install_folder_name, c.custom_install_folder, l.path
             FROM caves c
             JOIN games g ON g.id = c.game_id
             LEFT JOIN install_locations l ON l.id = c.install_location_id
             ORDER BY c.last_touched_at DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Cave {
                cave_id: row.get(0)?,
                game_id: row.get(1)?,
                title: row.get(2)?,
                classification: row.get(3)?,
                seconds_run: row.get(4)?,
                last_touched_at: row.get(5)?,
                installed_size: row.get(6)?,
                install_folder_name: row.get(7)?,
                custom_install_folder: row.get(8)?,
                location: row.get(9)?,
            })
        })?;
        let mut games = Vec::new();
        let mut seen = HashSet::new();
        for cave in rows {
            let cave = cave?;
            // A game installed twice (two uploads) is one game: the latest.
            if !is_game(cave.classification.as_deref()) || !seen.insert(cave.game_id) {
                continue;
            }
            games.push(cave.into_game());
        }
        Ok(games)
    }

    fn owned(&self, connection: &Connection) -> rusqlite::Result<Vec<ImportedGame>> {
        let mut statement = connection.prepare(
            "SELECT DISTINCT g.id, g.title, g.classification
             FROM download_keys k
             JOIN games g ON g.id = k.game_id
             ORDER BY g.title",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })?;
        let mut games = Vec::new();
        for row in rows {
            let (game_id, title, classification) = row?;
            let Some(title) = title.filter(|title| !title.trim().is_empty()) else {
                continue;
            };
            if is_game(classification.as_deref()) {
                games.push(itch_game(game_id, title.trim().to_owned()));
            }
        }
        Ok(games)
    }
}

struct Cave {
    cave_id: String,
    game_id: i64,
    title: Option<String>,
    classification: Option<String>,
    seconds_run: Option<i64>,
    last_touched_at: Option<String>,
    installed_size: Option<i64>,
    install_folder_name: Option<String>,
    custom_install_folder: Option<String>,
    location: Option<String>,
}

impl Cave {
    fn install_path(&self) -> Option<PathBuf> {
        if let Some(custom) = self
            .custom_install_folder
            .as_deref()
            .filter(|path| !path.is_empty())
        {
            return Some(PathBuf::from(custom));
        }
        let location = self.location.as_deref()?;
        let folder = self
            .install_folder_name
            .as_deref()
            .filter(|name| !name.is_empty())?;
        Some(PathBuf::from(location).join(folder))
    }

    fn into_game(self) -> ImportedGame {
        let install_path = self.install_path();
        let is_installed = install_path.as_ref().is_some_and(|path| path.is_dir());
        let title = self
            .title
            .clone()
            .filter(|title| !title.trim().is_empty())
            .unwrap_or_else(|| self.install_folder_name.clone().unwrap_or_default());
        let minutes = self.seconds_run.unwrap_or(0).max(0) / SECONDS_PER_MINUTE;
        ImportedGame {
            is_installed,
            launch: is_installed
                .then(|| LaunchTarget::Uri(format!("itch://caves/{}/launch", self.cave_id))),
            install_path,
            size_bytes: self
                .installed_size
                .and_then(|size| u64::try_from(size).ok()),
            playtime_minutes: u64::try_from(minutes).unwrap_or(0),
            last_played: self
                .last_touched_at
                .as_deref()
                .and_then(patina_core::dates::parse_iso_datetime),
            ..itch_game(self.game_id, title.trim().to_owned())
        }
    }
}

fn is_game(classification: Option<&str>) -> bool {
    classification.is_none_or(|classification| GAME_CLASSIFICATIONS.contains(&classification))
}

fn itch_game(game_id: i64, title: String) -> ImportedGame {
    ImportedGame {
        store: Store::Itch,
        external_id: game_id.to_string(),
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

impl LibrarySource for ItchSource {
    fn store(&self) -> Store {
        Store::Itch
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        let parse_error = |error: rusqlite::Error| ImportError::Parse {
            path: self.database.clone(),
            message: error.to_string(),
        };
        let connection = self.open()?;
        let mut games = self.installed(&connection).map_err(parse_error)?;
        let installed: HashSet<String> =
            games.iter().map(|game| game.external_id.clone()).collect();
        // Older databases may not have the purchases table yet.
        match self.owned(&connection) {
            Ok(owned) => games.extend(
                owned
                    .into_iter()
                    .filter(|game| !installed.contains(&game.external_id)),
            ),
            Err(error) => tracing::warn!(%error, "could not read the itch.io purchases"),
        }
        Ok(games)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A database with the tables and columns the itch app's butler uses.
    fn database(folder: &std::path::Path, games_root: &std::path::Path) -> PathBuf {
        let path = folder.join("butler.db");
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE games (id INTEGER PRIMARY KEY, url TEXT, title TEXT, short_text TEXT,
                     type TEXT, classification TEXT, cover_url TEXT, still_cover_url TEXT);
                 CREATE TABLE install_locations (id TEXT PRIMARY KEY, path TEXT);
                 CREATE TABLE caves (id TEXT PRIMARY KEY, game_id INTEGER, external_game_id INTEGER,
                     upload_id INTEGER, build_id INTEGER, morphing BOOLEAN, pinned BOOLEAN,
                     installed_at DATETIME, last_touched_at DATETIME, seconds_run INTEGER,
                     local_seconds_run INTEGER, local_last_run_at DATETIME, snoozed_at DATETIME,
                     verdict TEXT, settings TEXT, installed_size INTEGER, install_location_id TEXT,
                     install_folder_name TEXT, pathless BOOLEAN, custom_install_folder TEXT);
                 CREATE TABLE download_keys (id INTEGER PRIMARY KEY, game_id INTEGER,
                     created_at DATETIME, updated_at DATETIME, owner_id INTEGER);
                 INSERT INTO games (id, title, classification) VALUES
                     (1, 'A Short Hike', 'game'), (2, 'Bitsy', 'tool'),
                     (3, 'Celeste Classic', 'game'), (4, 'Pixel Font', 'assets');",
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO install_locations (id, path) VALUES ('loc', ?1)",
                [games_root.display().to_string()],
            )
            .unwrap();
        connection
            .execute_batch(
                "INSERT INTO caves (id, game_id, last_touched_at, seconds_run, installed_size,
                     install_location_id, install_folder_name, verdict) VALUES
                     ('cave-hike', 1, '2026-12-01 20:00:00.123456789+00:00', 7260, 412000000,
                      'loc', 'a-short-hike', '{\"basePath\":\"\",\"candidates\":[]}'),
                     ('cave-bitsy', 2, '2026-11-01 10:00:00+00:00', 60, 1000, 'loc', 'bitsy', '{}');
                 INSERT INTO download_keys (id, game_id, owner_id) VALUES
                     (10, 1, 7), (11, 3, 7), (12, 4, 7);",
            )
            .unwrap();
        path
    }

    #[test]
    fn lists_installed_and_bought_games() {
        let temp = tempfile::tempdir().unwrap();
        let games_root = temp.path().join("itch apps");
        std::fs::create_dir_all(games_root.join("a-short-hike")).unwrap();
        let source = ItchSource::at(database(temp.path(), &games_root));

        let games = source.scan().unwrap();
        let titles: Vec<&str> = games.iter().map(|game| game.title.as_str()).collect();
        assert_eq!(
            titles,
            ["A Short Hike", "Celeste Classic"],
            "tools and assets are left out"
        );

        let hike = &games[0];
        assert!(hike.is_installed);
        assert_eq!(hike.external_id, "1");
        assert_eq!(hike.install_path, Some(games_root.join("a-short-hike")));
        assert_eq!(hike.playtime_minutes, 121);
        assert_eq!(hike.size_bytes, Some(412_000_000));
        assert_eq!(hike.last_played, Some(1_796_155_200));
        assert_eq!(
            hike.launch,
            Some(LaunchTarget::Uri(
                "itch://caves/cave-hike/launch".to_owned()
            ))
        );

        let classic = &games[1];
        assert!(!classic.is_installed);
        assert_eq!(classic.launch, None);
    }

    #[test]
    fn a_missing_install_folder_is_not_installed() {
        let temp = tempfile::tempdir().unwrap();
        let source = ItchSource::at(database(temp.path(), &temp.path().join("gone")));
        let games = source.scan().unwrap();
        assert!(!games[0].is_installed);
        assert_eq!(games[0].launch, None);
    }

    #[test]
    fn an_unreadable_database_is_an_error() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("butler.db");
        std::fs::write(&path, b"not a database").unwrap();
        assert!(matches!(
            ItchSource::at(path).scan(),
            Err(ImportError::Parse { .. })
        ));
    }
}
