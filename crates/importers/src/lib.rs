//! Library sources. Each store or folder type implements [`LibrarySource`].
//!
//! Scans read files synchronously: callers on an async runtime run them in
//! `spawn_blocking`.

pub mod archive;
pub mod dat;
pub mod hashing;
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

fn read_to_string(path: &std::path::Path) -> Result<String, ImportError> {
    std::fs::read_to_string(path).map_err(|source| ImportError::Io {
        path: path.to_owned(),
        source,
    })
}
