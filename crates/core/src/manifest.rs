//! The `.patina/game.json` manifest stored next to every game in a library
//! folder, so a moved or restored library never needs a network call.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::game::{GameMetadata, Store};
use crate::platform::Platform;

pub const MANIFEST_DIR: &str = ".patina";
pub const MANIFEST_FILE: &str = "game.json";
pub const COVER_FILE: &str = "cover.jpg";
pub const HERO_FILE: &str = "hero.jpg";
pub const LOGO_FILE: &str = "logo.png";
pub const CURRENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameManifest {
    pub schema_version: u32,
    /// Stable id, a UUID. Survives moves between library folders.
    pub id: String,
    pub title: String,
    pub platform: Platform,
    /// File format, or for PC games the store folder (`steam`, `gog`, `native`).
    pub format: String,
    #[serde(default)]
    pub store: Option<Store>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub launch: LaunchManifest,
    /// Relative file path to `blake3:<hex>` checksum.
    #[serde(default)]
    pub checksums: BTreeMap<String, String>,
    #[serde(default)]
    pub metadata: GameMetadata,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct LaunchManifest {
    /// Path of the executable or main ROM file, relative to the game folder.
    pub executable: Option<String>,
    pub arguments: Vec<String>,
    /// Relative to the game folder. Defaults to the executable's folder.
    pub working_directory: Option<String>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ManifestError {
    #[error("the manifest is not valid JSON: {0}")]
    InvalidJson(String),
    #[error("the manifest uses schema version {0}, newer than this Patina understands")]
    UnsupportedSchema(u32),
    #[error("the manifest has an empty title")]
    EmptyTitle,
    #[error("the manifest path `{0}` leaves the game folder")]
    UnsafePath(String),
}

impl GameManifest {
    /// Parses and validates a manifest. Paths inside must stay inside the
    /// game folder: a manifest can come from a Depot or a copied library.
    pub fn parse(json: &str) -> Result<Self, ManifestError> {
        let manifest: Self = serde_json::from_str(json)
            .map_err(|error| ManifestError::InvalidJson(error.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.schema_version > CURRENT_SCHEMA_VERSION {
            return Err(ManifestError::UnsupportedSchema(self.schema_version));
        }
        if self.title.trim().is_empty() {
            return Err(ManifestError::EmptyTitle);
        }
        let launch_paths = [&self.launch.executable, &self.launch.working_directory];
        for path in launch_paths
            .into_iter()
            .flatten()
            .chain(self.checksums.keys())
        {
            if !is_contained_relative_path(path) {
                return Err(ManifestError::UnsafePath(path.clone()));
            }
        }
        Ok(())
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a manifest always serializes")
    }
}

/// True when `path` is relative and never climbs above its starting folder.
///
/// Manifests use `/` as separator, but a backslash is treated the same so a
/// manifest written on Windows cannot escape on Linux, or the reverse.
pub fn is_contained_relative_path(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    if normalized.is_empty() || normalized.starts_with('/') || has_drive_prefix(&normalized) {
        return false;
    }
    let mut depth: i32 = 0;
    for segment in normalized.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => depth += 1,
        }
    }
    true
}

fn has_drive_prefix(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> GameManifest {
        GameManifest {
            schema_version: 1,
            id: "0b6f2c1e-6a0e-4c8e-9a51-6f1c0e3f9a10".to_owned(),
            title: "Celeste Classic".to_owned(),
            platform: Platform::Pc,
            format: "native".to_owned(),
            store: Some(Store::Manual),
            version: Some("1.0".to_owned()),
            launch: LaunchManifest {
                executable: Some("bin/celeste".to_owned()),
                arguments: vec!["--fullscreen".to_owned()],
                working_directory: None,
            },
            checksums: BTreeMap::from([("bin/celeste".to_owned(), "blake3:00ff".to_owned())]),
            metadata: GameMetadata::default(),
        }
    }

    #[test]
    fn round_trips_through_json() {
        let manifest = sample();
        assert_eq!(GameManifest::parse(&manifest.to_json()), Ok(manifest));
    }

    #[test]
    fn accepts_a_minimal_manifest() {
        let json =
            r#"{"schema_version":1,"id":"x","title":"Tetris","platform":"gb","format":"gb"}"#;
        let manifest = GameManifest::parse(json).expect("minimal manifest is valid");
        assert_eq!(manifest.platform, Platform::Gb);
        assert!(manifest.launch.executable.is_none());
    }

    #[test]
    fn rejects_paths_that_leave_the_game_folder() {
        for path in [
            "../outside",
            "/etc/passwd",
            "a/../../b",
            "C:\\Windows\\x.exe",
            "..\\..\\x",
        ] {
            let mut manifest = sample();
            manifest.launch.executable = Some(path.to_owned());
            assert_eq!(
                manifest.validate(),
                Err(ManifestError::UnsafePath(path.to_owned())),
                "{path}"
            );
        }
    }

    #[test]
    fn allows_inner_parent_segments() {
        assert!(is_contained_relative_path("bin/../data/game.exe"));
        assert!(is_contained_relative_path("./game.exe"));
    }

    #[test]
    fn rejects_unsafe_checksum_keys() {
        let mut manifest = sample();
        manifest
            .checksums
            .insert("../../.bashrc".to_owned(), "blake3:00".to_owned());
        assert!(matches!(
            manifest.validate(),
            Err(ManifestError::UnsafePath(_))
        ));
    }

    #[test]
    fn rejects_newer_schemas_and_empty_titles() {
        let mut manifest = sample();
        manifest.schema_version = CURRENT_SCHEMA_VERSION + 1;
        assert_eq!(
            manifest.validate(),
            Err(ManifestError::UnsupportedSchema(2))
        );
        let mut manifest = sample();
        manifest.title = "  ".to_owned();
        assert_eq!(manifest.validate(), Err(ManifestError::EmptyTitle));
    }
}
