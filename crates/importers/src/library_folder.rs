//! Patina library folders: `<library>/<platform>/<format>/<game>/.patina/game.json`.
//!
//! A game folder whose manifest is missing or invalid is skipped with a
//! warning; one bad folder never hides the rest of the library.

use std::path::{Path, PathBuf};

use patina_core::game::Store;
use patina_core::manifest::{
    COVER_FILE, GameManifest, HERO_FILE, LOGO_FILE, MANIFEST_DIR, MANIFEST_FILE,
};
use patina_core::platform::Platform;

use crate::{Artwork, ImportError, ImportedGame, LaunchTarget, LibrarySource, read_to_string};

/// Depth of `.patina/game.json` below the library root:
/// platform, format, game, `.patina`, `game.json`.
const MANIFEST_DEPTH: usize = 5;

#[derive(Debug, Clone)]
pub struct LibraryFolderSource {
    root: PathBuf,
}

impl LibraryFolderSource {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn read_game(&self, manifest_path: &Path) -> Result<ImportedGame, ImportError> {
        let text = read_to_string(manifest_path)?;
        let manifest = GameManifest::parse(&text).map_err(|error| ImportError::Parse {
            path: manifest_path.to_owned(),
            message: error.to_string(),
        })?;
        let metadata_dir = manifest_path.parent().expect("manifest is inside .patina");
        let game_dir = metadata_dir
            .parent()
            .expect(".patina is inside the game folder");

        let launch = manifest.launch.executable.as_ref().map(|relative| {
            let path = game_dir.join(relative);
            if manifest.platform == Platform::Pc {
                LaunchTarget::Executable {
                    path,
                    arguments: manifest.launch.arguments.clone(),
                    working_directory: manifest
                        .launch
                        .working_directory
                        .as_ref()
                        .map(|dir| game_dir.join(dir)),
                }
            } else {
                LaunchTarget::Rom { path }
            }
        });
        let is_installed = launch.as_ref().is_some_and(|target| match target {
            LaunchTarget::Executable { path, .. } | LaunchTarget::Rom { path } => path.exists(),
            LaunchTarget::Uri(_) => true,
        });
        let artwork_file = |name: &str| {
            let path = metadata_dir.join(name);
            path.is_file().then_some(path)
        };

        Ok(ImportedGame {
            store: manifest.store.unwrap_or(Store::Manual),
            external_id: manifest.id.clone(),
            title: manifest.title.clone(),
            platform: manifest.platform,
            is_installed,
            install_path: Some(game_dir.to_owned()),
            size_bytes: None,
            playtime_minutes: 0,
            last_played: None,
            launch,
            artwork: Artwork {
                cover: artwork_file(COVER_FILE),
                hero: artwork_file(HERO_FILE),
                logo: artwork_file(LOGO_FILE),
                header: None,
                icon: None,
            },
            metadata: manifest.metadata.clone(),
            version: manifest.version.clone(),
            file_format: (manifest.platform != Platform::Pc).then(|| manifest.format.clone()),
            serial: None,
        })
    }
}

impl LibrarySource for LibraryFolderSource {
    fn store(&self) -> Store {
        Store::Manual
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        if !self.root.is_dir() {
            return Err(ImportError::Io {
                path: self.root.clone(),
                source: std::io::Error::from(std::io::ErrorKind::NotFound),
            });
        }
        let manifests = walkdir::WalkDir::new(&self.root)
            .min_depth(MANIFEST_DEPTH)
            .max_depth(MANIFEST_DEPTH)
            .follow_links(false)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|entry| {
                entry.file_name() == MANIFEST_FILE
                    && entry.path().parent().and_then(Path::file_name)
                        == Some(MANIFEST_DIR.as_ref())
            });

        let mut games = Vec::new();
        for entry in manifests {
            match self.read_game(entry.path()) {
                Ok(game) => games.push(game),
                Err(error) => tracing::warn!(%error, "skipping a game folder"),
            }
        }
        games.sort_by_key(|game| game.title.to_lowercase());
        Ok(games)
    }
}

/// Characters Windows refuses in file names.
const UNSAFE_NAME_CHARACTERS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// A folder name for a game title, safe on Windows and Linux.
pub fn folder_name(title: &str) -> String {
    let replaced: String = title
        .chars()
        .map(|character| {
            if UNSAFE_NAME_CHARACTERS.contains(&character) || character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect();
    let trimmed = replaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = trimmed.trim_end_matches('.').trim();
    if trimmed.is_empty() {
        "Game".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Where a game belongs inside a library folder.
pub fn game_folder(library: &Path, platform: Platform, format: &str, folder_name: &str) -> PathBuf {
    library
        .join(platform.info().folder)
        .join(format)
        .join(folder_name)
}

#[cfg(test)]
mod tests {
    use patina_core::manifest::{CURRENT_SCHEMA_VERSION, LaunchManifest};

    use super::*;

    #[test]
    fn folder_names_are_safe_on_windows() {
        assert_eq!(folder_name("Halo: Combat Evolved?"), "Halo Combat Evolved");
        assert_eq!(folder_name("Dots..."), "Dots");
        assert_eq!(folder_name("///"), "Game");
    }

    fn write_game(
        library: &Path,
        platform: Platform,
        format: &str,
        title: &str,
        executable: &str,
    ) -> PathBuf {
        let game_dir = game_folder(library, platform, format, title);
        std::fs::create_dir_all(game_dir.join(MANIFEST_DIR)).expect("create game folder");
        std::fs::write(game_dir.join(executable), b"game").expect("write executable");
        let manifest = GameManifest {
            schema_version: CURRENT_SCHEMA_VERSION,
            build: None,
            id: format!("id-{title}"),
            title: title.to_owned(),
            platform,
            format: format.to_owned(),
            store: None,
            version: Some("1.2".to_owned()),
            launch: LaunchManifest {
                executable: Some(executable.to_owned()),
                ..LaunchManifest::default()
            },
            checksums: Default::default(),
            metadata: Default::default(),
            setup: None,
        };
        std::fs::write(
            game_dir.join(MANIFEST_DIR).join(MANIFEST_FILE),
            manifest.to_json(),
        )
        .expect("write manifest");
        std::fs::write(game_dir.join(MANIFEST_DIR).join(COVER_FILE), b"jpg").expect("write cover");
        game_dir
    }

    #[test]
    fn finds_games_in_the_layout() {
        let library = tempfile::tempdir().expect("temp dir");
        write_game(
            library.path(),
            Platform::Pc,
            "native",
            "Celeste Classic",
            "celeste",
        );
        write_game(library.path(), Platform::Gba, "gba", "Anguna", "anguna.gba");

        let games = LibraryFolderSource::new(library.path())
            .scan()
            .expect("scan");

        assert_eq!(games.len(), 2);
        let anguna = &games[0];
        assert_eq!(anguna.title, "Anguna");
        assert_eq!(anguna.platform, Platform::Gba);
        assert!(anguna.is_installed);
        assert!(matches!(anguna.launch, Some(LaunchTarget::Rom { .. })));
        assert!(anguna.artwork.cover.is_some());
        assert_eq!(anguna.store, Store::Manual);

        let celeste = &games[1];
        assert!(matches!(
            celeste.launch,
            Some(LaunchTarget::Executable { .. })
        ));
        assert_eq!(celeste.version.as_deref(), Some("1.2"));
    }

    #[test]
    fn a_missing_executable_means_not_installed() {
        let library = tempfile::tempdir().expect("temp dir");
        let game_dir = write_game(library.path(), Platform::Pc, "native", "Gone", "gone.exe");
        std::fs::remove_file(game_dir.join("gone.exe")).expect("remove");

        let games = LibraryFolderSource::new(library.path())
            .scan()
            .expect("scan");
        assert!(!games[0].is_installed);
    }

    #[test]
    fn skips_invalid_manifests_and_keeps_the_rest() {
        let library = tempfile::tempdir().expect("temp dir");
        write_game(library.path(), Platform::Pc, "native", "Good", "good");
        let bad = game_folder(library.path(), Platform::Pc, "native", "Bad");
        std::fs::create_dir_all(bad.join(MANIFEST_DIR)).expect("create");
        std::fs::write(
            bad.join(MANIFEST_DIR).join(MANIFEST_FILE),
            r#"{"schema_version":1,"id":"x","title":"Bad","platform":"pc","format":"native","launch":{"executable":"../../../../evil"}}"#,
        )
        .expect("write");

        let games = LibraryFolderSource::new(library.path())
            .scan()
            .expect("scan");
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].title, "Good");
    }

    #[test]
    fn a_missing_library_is_an_error() {
        let result = LibraryFolderSource::new("/nonexistent/library").scan();
        assert!(matches!(result, Err(ImportError::Io { .. })));
    }
}
