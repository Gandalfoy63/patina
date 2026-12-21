//! Ubisoft Connect (Windows): each install is a key under
//! `HKLM\SOFTWARE\Ubisoft\Launcher\Installs\<id>` with its `InstallDir`.
//! Games start through Ubisoft Connect (`uplay://launch/<id>/0`), which
//! signs the player in.

use std::path::PathBuf;

use patina_core::game::Store;

use crate::{ImportError, ImportedGame, LaunchTarget, LibrarySource};

#[derive(Debug, Clone, Default)]
pub struct UbisoftSource {
    /// Game ids with their install folders.
    installs: Vec<(String, PathBuf)>,
}

impl UbisoftSource {
    pub fn new(installs: Vec<(String, PathBuf)>) -> Self {
        Self { installs }
    }

    pub fn detect() -> Option<Self> {
        let installs = registry_installs();
        (!installs.is_empty()).then(|| Self::new(installs))
    }

    pub fn location(&self) -> String {
        "Ubisoft Connect".to_owned()
    }
}

#[cfg(windows)]
fn registry_installs() -> Vec<(String, PathBuf)> {
    crate::uninstall::machine_subkey_strings(r"SOFTWARE\Ubisoft\Launcher\Installs", "InstallDir")
        .into_iter()
        .map(|(id, folder)| (id, PathBuf::from(folder.replace('/', "\\"))))
        .collect()
}

#[cfg(not(windows))]
fn registry_installs() -> Vec<(String, PathBuf)> {
    Vec::new()
}

impl LibrarySource for UbisoftSource {
    fn store(&self) -> Store {
        Store::Ubisoft
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        Ok(self
            .installs
            .iter()
            .filter(|(id, folder)| {
                id.chars().all(|character| character.is_ascii_digit()) && folder.is_dir()
            })
            .filter_map(|(id, folder)| {
                // Ubisoft Connect names the folder after the game.
                let title = folder.file_name()?.to_string_lossy().trim().to_owned();
                Some(ImportedGame {
                    is_installed: true,
                    install_path: Some(folder.clone()),
                    launch: Some(LaunchTarget::Uri(format!("uplay://launch/{id}/0"))),
                    ..ImportedGame::pc(Store::Ubisoft, id.clone(), title)
                })
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_installed_ubisoft_games() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp
            .path()
            .join("Ubisoft Game Launcher/games/Rayman Legends");
        std::fs::create_dir_all(&game).unwrap();
        let source = UbisoftSource::new(vec![
            ("635".to_owned(), game.clone()),
            ("720".to_owned(), temp.path().join("gone")),
            ("../x".to_owned(), game.clone()),
        ]);
        let games = source.scan().unwrap();
        assert_eq!(games.len(), 1, "missing folders and odd ids are skipped");
        assert_eq!(games[0].title, "Rayman Legends");
        assert_eq!(
            games[0].launch,
            Some(LaunchTarget::Uri("uplay://launch/635/0".to_owned()))
        );
    }
}
