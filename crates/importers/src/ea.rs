//! EA app (Windows): installed games are in Windows' program list, and each
//! one's folder holds `__Installer\installerdata.xml` with its content ids.
//! Games start through the EA app (`origin2://game/launch`), which signs the
//! player in.

use std::path::{Path, PathBuf};

use patina_core::game::Store;
use quick_xml::Reader;
use quick_xml::events::Event;

use crate::uninstall::UninstallEntry;
use crate::{ImportError, ImportedGame, LaunchTarget, LibrarySource};

const INSTALLER_DATA: [&str; 2] = ["__Installer", "installerdata.xml"];

#[derive(Debug, Clone, Default)]
pub struct EaSource {
    programs: Vec<UninstallEntry>,
}

/// What an `installerdata.xml` says about its game.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstallerData {
    pub content_ids: Vec<String>,
    /// The English title, or the first one.
    pub title: Option<String>,
}

impl EaSource {
    pub fn new(programs: Vec<UninstallEntry>) -> Self {
        Self { programs }
    }

    pub fn detect() -> Option<Self> {
        let programs: Vec<UninstallEntry> = crate::uninstall::entries()
            .into_iter()
            .filter(|program| {
                program
                    .install_location
                    .as_deref()
                    .is_some_and(|folder| installer_data_path(folder).is_file())
            })
            .collect();
        (!programs.is_empty()).then(|| Self::new(programs))
    }

    pub fn location(&self) -> String {
        "EA app".to_owned()
    }
}

fn installer_data_path(folder: &Path) -> PathBuf {
    INSTALLER_DATA
        .iter()
        .fold(folder.to_path_buf(), |path, part| path.join(part))
}

/// Reads the content ids and title from an `installerdata.xml`.
pub fn parse_installer_data(text: &str) -> InstallerData {
    let mut reader = Reader::from_str(text);
    let mut data = InstallerData::default();
    let mut english_title = None;
    let mut element = String::new();
    let mut text = String::new();
    let mut is_english = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(start)) => {
                element = start.local_name().as_ref().to_ascii_lowercase();
                text.clear();
                is_english = start.attributes().flatten().any(|attribute| {
                    attribute.key.local_name().as_ref() == "locale"
                        && attribute.value.as_ref().eq_ignore_ascii_case("en_US")
                });
            }
            Ok(Event::Text(content)) => text.push_str(&content.xml10_content()),
            Ok(Event::GeneralRef(reference)) => {
                text.push_str(&crate::xml::resolve_reference(&reference))
            }
            Ok(Event::End(_)) => {
                let value = std::mem::take(&mut text).trim().to_owned();
                if value.is_empty() {
                    element.clear();
                    continue;
                }
                match element.as_str() {
                    "contentid" if !data.content_ids.contains(&value) => {
                        data.content_ids.push(value)
                    }
                    "gametitle" => {
                        if is_english && english_title.is_none() {
                            english_title = Some(value.clone());
                        }
                        if data.title.is_none() {
                            data.title = Some(value);
                        }
                    }
                    _ => {}
                }
                element.clear();
            }
            Ok(Event::Eof) | Err(_) => break,
            Ok(_) => {}
        }
    }
    if english_title.is_some() {
        data.title = english_title;
    }
    data
}

fn is_safe_content_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_.-:".contains(character))
}

impl LibrarySource for EaSource {
    fn store(&self) -> Store {
        Store::Ea
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        let mut games: Vec<ImportedGame> = Vec::new();
        for program in &self.programs {
            let Some(folder) = program
                .install_location
                .clone()
                .filter(|folder| folder.is_dir())
            else {
                continue;
            };
            let path = installer_data_path(&folder);
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let data = parse_installer_data(&text);
            let content_ids: Vec<&str> = data
                .content_ids
                .iter()
                .map(String::as_str)
                .filter(|id| is_safe_content_id(id))
                .collect();
            let Some(first_id) = content_ids.first() else {
                tracing::warn!("an EA game has no content id, skipping it");
                continue;
            };
            if games.iter().any(|game| game.external_id == *first_id) {
                continue;
            }
            let title = data.title.unwrap_or_else(|| program.display_name.clone());
            games.push(ImportedGame {
                is_installed: true,
                install_path: Some(folder),
                launch: Some(LaunchTarget::Uri(format!(
                    "origin2://game/launch?offerIds={}",
                    content_ids.join(",")
                ))),
                ..ImportedGame::pc(Store::Ea, *first_id, title)
            });
        }
        Ok(games)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INSTALLER_DATA_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<DiPManifest version="4.0">
  <buildMetaData><featureFlags autoUpdateEnabled="1"/></buildMetaData>
  <contentIDs>
    <contentID>1026023</contentID>
    <contentID>1026023</contentID>
    <contentID>196316</contentID>
  </contentIDs>
  <gameTitles>
    <gameTitle locale="fr_FR">Titanfall 2 (FR)</gameTitle>
    <gameTitle locale="en_US">Titanfall&#8482; 2</gameTitle>
  </gameTitles>
  <runtime>
    <launcher><filePath>[HKEY_LOCAL_MACHINE\SOFTWARE\Respawn\Titanfall2\Install Dir]Titanfall2.exe</filePath></launcher>
  </runtime>
</DiPManifest>"#;

    #[test]
    fn reads_installer_data() {
        let data = parse_installer_data(INSTALLER_DATA_XML);
        assert_eq!(data.content_ids, ["1026023", "196316"]);
        assert_eq!(data.title.as_deref(), Some("Titanfall\u{2122} 2"));
    }

    #[test]
    fn lists_installed_ea_games() {
        let temp = tempfile::tempdir().unwrap();
        let game = temp.path().join("EA Games/Titanfall2");
        std::fs::create_dir_all(game.join("__Installer")).unwrap();
        std::fs::write(
            game.join("__Installer/installerdata.xml"),
            INSTALLER_DATA_XML,
        )
        .unwrap();
        let program = UninstallEntry {
            display_name: "Titanfall 2".to_owned(),
            publisher: "Electronic Arts".to_owned(),
            install_location: Some(game.clone()),
            uninstall_string: String::new(),
        };
        let games = EaSource::new(vec![program.clone(), program])
            .scan()
            .unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].external_id, "1026023");
        assert_eq!(
            games[0].launch,
            Some(LaunchTarget::Uri(
                "origin2://game/launch?offerIds=1026023,196316".to_owned()
            ))
        );
    }
}
