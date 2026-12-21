//! Amazon Games: games installed with the Amazon Games app (Windows, its
//! `GameInstallInfo.sqlite` opened read-only, started with
//! `amazon-games://play/<id>`), and the games Heroic's nile knows, installed
//! or owned, started through Heroic.

use std::path::{Path, PathBuf};
use std::time::Duration;

use patina_core::game::Store;
use rusqlite::{Connection, OpenFlags};

use crate::heroic::{Heroic, HeroicGame, HeroicRunner};
use crate::{ImportError, ImportedGame, LaunchTarget, LibrarySource};

const BUSY_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Default)]
pub struct AmazonSource {
    /// The Amazon Games app's install database.
    database: Option<PathBuf>,
    heroic: Option<Heroic>,
}

impl AmazonSource {
    pub fn new(database: Option<PathBuf>, heroic: Option<Heroic>) -> Self {
        Self { database, heroic }
    }

    pub fn detect() -> Option<Self> {
        let database = dirs::data_local_dir()
            .map(|local| local.join(r"Amazon Games\Data\Games\Sql\GameInstallInfo.sqlite"))
            .filter(|path| cfg!(windows) && path.is_file());
        let heroic = Heroic::detect().filter(|heroic| {
            heroic
                .root()
                .join("store_cache/nile_library.json")
                .is_file()
                || heroic
                    .root()
                    .join("nile_config/nile/installed.json")
                    .is_file()
        });
        if database.is_none() && heroic.is_none() {
            return None;
        }
        Some(Self::new(database, heroic))
    }

    pub fn location(&self) -> String {
        [
            self.database.as_ref().map(|_| "Amazon Games".to_owned()),
            self.heroic
                .as_ref()
                .map(|heroic| heroic.root().display().to_string()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
    }
}

/// Installed games from the Amazon Games app's database.
fn app_games(database: &Path) -> Result<Vec<ImportedGame>, ImportError> {
    let parse_error = |error: rusqlite::Error| ImportError::Parse {
        path: database.to_owned(),
        message: error.to_string(),
    };
    let connection = Connection::open_with_flags(
        database,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(parse_error)?;
    connection.busy_timeout(BUSY_TIMEOUT).map_err(parse_error)?;
    let mut statement = connection
        .prepare(
            "SELECT Id, ProductTitle, InstallDirectory FROM DbSet
             WHERE Installed = 1 ORDER BY ProductTitle",
        )
        .map_err(parse_error)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(parse_error)?;
    let mut games = Vec::new();
    for row in rows {
        let (id, title, folder) = row.map_err(parse_error)?;
        let (Some(title), Some(folder)) = (title, folder) else {
            continue;
        };
        let folder = PathBuf::from(folder);
        if title.trim().is_empty() || !folder.is_dir() {
            continue;
        }
        games.push(ImportedGame {
            is_installed: true,
            launch: Some(LaunchTarget::Uri(format!("amazon-games://play/{id}"))),
            install_path: Some(folder),
            ..ImportedGame::pc(Store::Amazon, id, title.trim())
        });
    }
    Ok(games)
}

fn heroic_game(game: HeroicGame) -> ImportedGame {
    let is_installed = game.is_installed();
    ImportedGame {
        is_installed,
        launch: is_installed
            .then(|| LaunchTarget::Uri(Heroic::launch_uri(HeroicRunner::Nile, &game.app_name))),
        install_path: game.install_path.filter(|_| is_installed),
        size_bytes: game.size_bytes,
        version: game.version,
        ..ImportedGame::pc(Store::Amazon, game.app_name, game.title)
    }
}

impl LibrarySource for AmazonSource {
    fn store(&self) -> Store {
        Store::Amazon
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        let mut games = match &self.database {
            Some(database) => app_games(database)?,
            None => Vec::new(),
        };
        if let Some(heroic) = &self.heroic {
            for game in heroic.amazon_games()? {
                let game = heroic_game(game);
                crate::add_store_game(&mut games, game);
            }
        }
        Ok(games)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_amazon_games_database() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("Amazon Games/Library/Wheels of Aurelia");
        std::fs::create_dir_all(&game).unwrap();
        let database = temp.path().join("GameInstallInfo.sqlite");
        let connection = Connection::open(&database).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE DbSet (Id TEXT PRIMARY KEY, ProductTitle TEXT, InstallDirectory TEXT,
                     Installed INTEGER, ProductAsin TEXT, InstallDate TEXT);
                 INSERT INTO DbSet (Id, ProductTitle, InstallDirectory, Installed) VALUES
                     ('amzn1.adg.product.2222', 'Uninstalled Game', 'C:/nowhere', 0),
                     ('amzn1.adg.product.3333', 'Gone Game', 'C:/nowhere', 1);",
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO DbSet (Id, ProductTitle, InstallDirectory, Installed)
                 VALUES ('amzn1.adg.product.1111', 'Wheels of Aurelia', ?1, 1)",
                [game.display().to_string()],
            )
            .unwrap();

        let games = AmazonSource::new(Some(database), None).scan().unwrap();
        assert_eq!(
            games.len(),
            1,
            "uninstalled and missing folders are skipped"
        );
        assert_eq!(games[0].title, "Wheels of Aurelia");
        assert_eq!(
            games[0].launch,
            Some(LaunchTarget::Uri(
                "amazon-games://play/amzn1.adg.product.1111".to_owned()
            ))
        );
    }

    #[test]
    fn heroic_amazon_games_launch_through_heroic() {
        let (_temp, heroic) = crate::heroic::tests::fixture();
        let games = AmazonSource::new(None, Some(heroic)).scan().unwrap();
        assert_eq!(games.len(), 2);
        assert_eq!(
            games[0].launch,
            Some(LaunchTarget::Uri(
                "heroic://launch?appName=amzn1.adg.product.1111&runner=nile".to_owned()
            ))
        );
        assert!(!games[1].is_installed);
    }
}
