//! Battle.net (Windows): installed games are in Windows' program list, with
//! an uninstall command naming Battle.net and the game's install id
//! (`--uid=wow_enus`). Games start through the Battle.net app
//! (`Battle.net.exe --exec="launch <product>"`), which signs the player in.

use std::path::PathBuf;

use patina_core::game::Store;

use crate::uninstall::UninstallEntry;
use crate::{ImportError, ImportedGame, LaunchTarget, LibrarySource};

/// Install id prefix and Battle.net product code of each game, as listed by
/// Playnite's Battle.net plugin (MIT).
const PRODUCTS: &[(&str, &str)] = &[
    ("wow", "WoW"),
    ("diablo3", "D3"),
    ("s2", "S2"),
    ("s1", "S1"),
    ("hs_beta", "WTCG"),
    ("heroes", "Hero"),
    ("prometheus", "Pro"),
    ("viper", "VIPR"),
    ("odin", "ODIN"),
    ("w3", "W3"),
    ("lazarus", "LAZR"),
    ("zeus", "ZEUS"),
    ("wlby", "WLBY"),
    ("osi", "OSI"),
    ("rtro", "RTRO"),
    ("fore", "FORE"),
    ("anbs", "ANBS"),
    ("auks", "AUKS"),
    ("fen", "Fen"),
    ("d1", "D1"),
    ("w1r", "W1R"),
    ("w2r", "W2R"),
    ("w1", "W1"),
    ("w2", "W2"),
    ("gryphon", "GRY"),
    ("aris", "ARIS"),
    ("scorpio", "SCOR"),
    ("arkansas", "ARK"),
    ("libra", "LBRA"),
    ("pinta", "PNTA"),
    ("aqua", "AQUA"),
];

#[derive(Debug, Clone, Default)]
pub struct BattlenetSource {
    client: Option<PathBuf>,
    programs: Vec<UninstallEntry>,
}

impl BattlenetSource {
    pub fn new(client: Option<PathBuf>, programs: Vec<UninstallEntry>) -> Self {
        Self { client, programs }
    }

    pub fn detect() -> Option<Self> {
        let programs = crate::uninstall::entries();
        let client = programs
            .iter()
            .filter(|program| program.display_name == "Battle.net")
            .filter_map(|program| program.install_location.as_ref())
            .map(|folder| folder.join("Battle.net.exe"))
            .find(|path| path.is_file())
            .or_else(|| {
                std::env::var_os("ProgramFiles(x86)")
                    .map(|folder| PathBuf::from(folder).join(r"Battle.net\Battle.net.exe"))
                    .filter(|path| path.is_file())
            });
        client.is_some().then(|| Self::new(client, programs))
    }

    pub fn location(&self) -> String {
        "Battle.net".to_owned()
    }
}

/// The install id in an uninstall command: `... Battle.net ... --uid=wow_enus ...`.
fn install_id(uninstall_string: &str) -> Option<&str> {
    let lower = uninstall_string.to_ascii_lowercase();
    if !lower.contains("battle.net") {
        return None;
    }
    let start = lower.find("--uid=")? + "--uid=".len();
    let rest = &uninstall_string[start..];
    let end = rest
        .find(|character: char| character.is_whitespace() || character == '"')
        .unwrap_or(rest.len());
    Some(&rest[..end]).filter(|id| !id.is_empty())
}

/// The product code for an install id; the longest matching prefix wins,
/// so `w1r_enus` is Warcraft: Remastered rather than the original.
fn product_code(install_id: &str) -> Option<&'static str> {
    let lower = install_id.to_ascii_lowercase();
    PRODUCTS
        .iter()
        .filter(|(prefix, _)| lower.starts_with(prefix))
        .max_by_key(|(prefix, _)| prefix.len())
        .map(|(_, code)| *code)
}

impl LibrarySource for BattlenetSource {
    fn store(&self) -> Store {
        Store::Battlenet
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        let mut games: Vec<ImportedGame> = Vec::new();
        for program in &self.programs {
            let is_test_build =
                program.display_name.ends_with("Test") || program.display_name.ends_with("Beta");
            let Some(code) = install_id(&program.uninstall_string).and_then(product_code) else {
                continue;
            };
            let Some(folder) = program
                .install_location
                .clone()
                .filter(|folder| folder.is_dir())
            else {
                continue;
            };
            if is_test_build || games.iter().any(|game| game.external_id == code) {
                continue;
            }
            let launch = self.client.as_ref().map(|client| LaunchTarget::Executable {
                path: client.clone(),
                arguments: vec![format!("--exec=launch {code}")],
                working_directory: None,
            });
            games.push(ImportedGame {
                is_installed: true,
                install_path: Some(folder),
                launch,
                ..ImportedGame::pc(Store::Battlenet, code, program.display_name.clone())
            });
        }
        Ok(games)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(name: &str, uninstall: &str, folder: Option<PathBuf>) -> UninstallEntry {
        UninstallEntry {
            display_name: name.to_owned(),
            publisher: "Blizzard Entertainment".to_owned(),
            install_location: folder,
            uninstall_string: uninstall.to_owned(),
        }
    }

    #[test]
    fn reads_install_ids_and_product_codes() {
        assert_eq!(
            install_id(
                r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --lang=enUS --uid=wow_enus --displayname="World of Warcraft""#
            ),
            Some("wow_enus")
        );
        assert_eq!(
            install_id("C:\\Games\\other\\uninstall.exe --uid=wow"),
            None
        );
        assert_eq!(product_code("w1r_enus"), Some("W1R"));
        assert_eq!(product_code("w1_enus"), Some("W1"));
        assert_eq!(product_code("fenris"), Some("Fen"));
        assert_eq!(product_code("unknown"), None);
    }

    #[test]
    fn lists_installed_battlenet_games() {
        let temp = tempfile::tempdir().unwrap();
        let diablo = temp.path().join("Diablo IV");
        std::fs::create_dir_all(&diablo).unwrap();
        let client = temp.path().join("Battle.net/Battle.net.exe");
        let uninstaller =
            r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --lang=enUS"#;
        let source = BattlenetSource::new(
            Some(client.clone()),
            vec![
                program(
                    "Diablo IV",
                    &format!("{uninstaller} --uid=fenris --displayname=x"),
                    Some(diablo.clone()),
                ),
                program(
                    "Diablo IV Beta",
                    &format!("{uninstaller} --uid=fenris_beta "),
                    Some(diablo.clone()),
                ),
                program(
                    "Overwatch",
                    &format!("{uninstaller} --uid=prometheus "),
                    None,
                ),
                program("Notepad++", "C:\\npp\\uninstall.exe", Some(diablo.clone())),
            ],
        );
        let games = source.scan().unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].title, "Diablo IV");
        assert_eq!(games[0].external_id, "Fen");
        assert_eq!(
            games[0].launch,
            Some(LaunchTarget::Executable {
                path: client,
                arguments: vec!["--exec=launch Fen".to_owned()],
                working_directory: None,
            })
        );
    }
}
