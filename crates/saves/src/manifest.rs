//! Ludusavi's manifest: where each PC game keeps its save files.
//! <https://github.com/mtkennerly/ludusavi-manifest>, MIT.
//!
//! Only what saves need is kept: file rules with their tags and conditions,
//! Steam and GOG ids, and aliases. Registry saves are not read.

use std::collections::HashMap;

use serde::Deserialize;

use crate::SaveError;

/// Large enough for the whole manifest (about 18 MB, a few million events),
/// still a ceiling for a damaged or hostile download.
const MAX_EVENTS: usize = 40_000_000;
const MAX_NODES: usize = 10_000_000;
const MAX_SCALAR_BYTES: usize = 256 * 1024 * 1024;
const MAX_ALIAS_HOPS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Windows,
    Linux,
    Mac,
}

impl Os {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "windows" => Some(Self::Windows),
            "linux" => Some(Self::Linux),
            "mac" => Some(Self::Mac),
            _ => None,
        }
    }
}

/// A condition on a file rule: every field set must match.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Condition {
    pub os: Option<Os>,
    /// The manifest's store name: `steam`, `gog`, `epic`, `uplay`,
    /// `microsoft`, `origin`.
    pub store: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRule {
    /// A path with placeholders and glob patterns: `<base>/Saves/*.sav`.
    pub path: String,
    pub is_save: bool,
    pub is_config: bool,
    /// Empty means always.
    pub when: Vec<Condition>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ManifestGame {
    pub name: String,
    pub files: Vec<FileRule>,
}

#[derive(Debug, Default)]
pub struct Manifest {
    games: HashMap<String, ManifestGame>,
    aliases: HashMap<String, String>,
    by_steam_id: HashMap<u64, String>,
    by_gog_id: HashMap<u64, String>,
    by_title: HashMap<String, String>,
}

#[derive(Deserialize)]
struct RawGame {
    #[serde(default)]
    files: HashMap<String, RawFile>,
    #[serde(default)]
    steam: Option<RawId>,
    #[serde(default)]
    gog: Option<RawId>,
    #[serde(default)]
    alias: Option<String>,
}

#[derive(Deserialize, Default)]
struct RawFile {
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    when: Vec<RawCondition>,
}

#[derive(Deserialize, Default)]
struct RawCondition {
    #[serde(default)]
    os: Option<String>,
    #[serde(default)]
    store: Option<String>,
}

#[derive(Deserialize)]
struct RawId {
    #[serde(default)]
    id: Option<u64>,
}

/// Lowercase words, so `DOOM™ Eternal` finds `Doom Eternal`.
pub fn title_key(title: &str) -> String {
    title
        .split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self, SaveError> {
        let options = serde_saphyr::options! {
            budget: serde_saphyr::budget! {
                max_events: MAX_EVENTS,
                max_nodes: MAX_NODES,
                max_total_scalar_bytes: MAX_SCALAR_BYTES,
            },
        };
        let raw: HashMap<String, RawGame> = serde_saphyr::from_str_with_options(text, options)
            .map_err(|error| SaveError::Manifest(error.to_string()))?;
        let mut manifest = Self::default();
        for (name, game) in raw {
            if let Some(target) = game.alias {
                manifest
                    .by_title
                    .entry(title_key(&name))
                    .or_insert_with(|| name.clone());
                manifest.aliases.insert(name, target);
                continue;
            }
            let files: Vec<FileRule> = game
                .files
                .into_iter()
                .map(|(path, file)| FileRule {
                    is_save: file.tags.iter().any(|tag| tag == "save"),
                    is_config: file.tags.iter().any(|tag| tag == "config"),
                    when: file
                        .when
                        .into_iter()
                        .map(|condition| Condition {
                            os: condition.os.as_deref().and_then(Os::parse),
                            store: condition.store,
                        })
                        .collect(),
                    path,
                })
                .collect();
            if files.is_empty() {
                continue;
            }
            if let Some(id) = game.steam.and_then(|steam| steam.id) {
                manifest.by_steam_id.insert(id, name.clone());
            }
            if let Some(id) = game.gog.and_then(|gog| gog.id) {
                manifest.by_gog_id.insert(id, name.clone());
            }
            manifest
                .by_title
                .entry(title_key(&name))
                .or_insert_with(|| name.clone());
            let mut files = files;
            files.sort_by(|left, right| left.path.cmp(&right.path));
            manifest
                .games
                .insert(name.clone(), ManifestGame { name, files });
        }
        Ok(manifest)
    }

    pub fn len(&self) -> usize {
        self.games.len()
    }

    pub fn is_empty(&self) -> bool {
        self.games.is_empty()
    }

    fn by_name(&self, name: &str) -> Option<&ManifestGame> {
        let mut name = name;
        for _ in 0..MAX_ALIAS_HOPS {
            if let Some(game) = self.games.get(name) {
                return Some(game);
            }
            name = self.aliases.get(name)?;
        }
        None
    }

    /// The game by store id first, then by title.
    pub fn find(
        &self,
        title: &str,
        steam_id: Option<u64>,
        gog_id: Option<u64>,
    ) -> Option<&ManifestGame> {
        steam_id
            .and_then(|id| self.by_steam_id.get(&id))
            .or_else(|| gog_id.and_then(|id| self.by_gog_id.get(&id)))
            .or_else(|| self.by_title.get(&title_key(title)))
            .and_then(|name| self.by_name(name))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const SAMPLE: &str = r#"
Celeste:
  cloud:
    steam: true
  files:
    "<base>/Saves/*.celeste":
      tags:
        - save
      when:
        - os: windows
    "<xdgData>/Celeste/Saves/*.celeste":
      tags:
        - save
      when:
        - os: linux
    "<winLocalAppData>/Packages/Celeste/wgs":
      tags:
        - save
      when:
        - os: windows
          store: microsoft
  installDir:
    Celeste: {}
  steam:
    id: 504230
"Hollow Knight":
  files:
    "<winLocalAppDataLow>/Team Cherry/Hollow Knight/user*.dat":
      tags:
        - save
      when:
        - os: windows
    "<winLocalAppDataLow>/Team Cherry/Hollow Knight/<storeUserId>/user*.dat":
      tags:
        - save
      when:
        - os: windows
          store: gog
  gog:
    id: 1308320804
"Hollow Knight: Voidheart Edition":
  alias: Hollow Knight
"No Saves Here":
  installDir:
    NoSaves: {}
  steam:
    id: 1
"#;

    #[test]
    fn reads_rules_ids_and_aliases() {
        let manifest = Manifest::parse(SAMPLE).unwrap();
        assert_eq!(manifest.len(), 2, "games without files are left out");

        let celeste = manifest.find("Celeste", Some(504_230), None).unwrap();
        assert_eq!(celeste.files.len(), 3);
        let windows = &celeste.files[0];
        assert_eq!(windows.path, "<base>/Saves/*.celeste");
        assert!(windows.is_save);
        assert_eq!(windows.when[0].os, Some(Os::Windows));
        let store = celeste
            .files
            .iter()
            .find(|rule| rule.path.contains("Packages"))
            .unwrap();
        assert_eq!(store.when[0].store.as_deref(), Some("microsoft"));

        assert_eq!(
            manifest
                .find("whatever", None, Some(1_308_320_804))
                .unwrap()
                .name,
            "Hollow Knight"
        );
        assert_eq!(
            manifest.find("HOLLOW KNIGHT™", None, None).unwrap().name,
            "Hollow Knight"
        );
        assert_eq!(
            manifest
                .find("Hollow Knight: Voidheart Edition", None, None)
                .unwrap()
                .name,
            "Hollow Knight",
            "aliases lead to their game"
        );
        assert!(manifest.find("No Saves Here", Some(1), None).is_none());
    }

    /// Parses the real manifest when `PATINA_SAVES_MANIFEST` points at a
    /// downloaded copy: `cargo test -p patina-saves -- --ignored`.
    #[test]
    #[ignore = "needs a downloaded manifest"]
    fn parses_the_published_manifest() {
        let path = std::env::var_os("PATINA_SAVES_MANIFEST").expect("PATINA_SAVES_MANIFEST");
        let text = std::fs::read_to_string(path).unwrap();
        let started = std::time::Instant::now();
        let manifest = Manifest::parse(&text).unwrap();
        println!("{} games in {:?}", manifest.len(), started.elapsed());
        assert!(manifest.len() > 10_000);
        assert!(manifest.find("Celeste", Some(504_230), None).is_some());
    }

    #[test]
    fn refuses_a_damaged_manifest() {
        assert!(matches!(
            Manifest::parse("Celeste: [unclosed"),
            Err(SaveError::Manifest(_))
        ));
    }
}
