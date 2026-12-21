//! PC saves: where each game keeps them (Ludusavi's manifest), finding them
//! on this computer or in a Wine prefix, and snapshots that move them
//! between computers.
//!
//! Everything here reads and writes files synchronously: callers on an async
//! runtime run it in `spawn_blocking`.

pub mod emulator;
pub mod manifest;
pub mod resolve;
pub mod snapshot;

pub use manifest::{Manifest, ManifestGame, Os};
pub use resolve::{SaveContext, SaveFile, WindowsFolders};

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("the save manifest could not be read: {0}")]
    Manifest(String),
    #[error("the save snapshot is not usable: {0}")]
    Archive(String),
    #[error("the game has no save files yet")]
    NothingToSave,
    #[error("the save files are larger than Patina backs up")]
    TooLarge,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

impl From<zip::result::ZipError> for SaveError {
    fn from(error: zip::result::ZipError) -> Self {
        Self::Archive(error.to_string())
    }
}
