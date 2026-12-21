//! Games, the stores they come from, and their metadata.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where a copy of a game comes from. One game can have several sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Store {
    Steam,
    Gog,
    Epic,
    Itch,
    Ea,
    Ubisoft,
    Battlenet,
    Xbox,
    Amazon,
    /// A folder the user added: ROMs, DRM-free games, the Patina library layout.
    Manual,
    Depot,
    /// A library source plugin: the external id is `<plugin id>:<its id>`.
    Plugin,
}

impl Store {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Steam => "steam",
            Self::Gog => "gog",
            Self::Epic => "epic",
            Self::Itch => "itch",
            Self::Ea => "ea",
            Self::Ubisoft => "ubisoft",
            Self::Battlenet => "battlenet",
            Self::Xbox => "xbox",
            Self::Amazon => "amazon",
            Self::Manual => "manual",
            Self::Depot => "depot",
            Self::Plugin => "plugin",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        ALL_STORES.iter().copied().find(|store| store.id() == id)
    }
}

pub const ALL_STORES: [Store; 12] = [
    Store::Steam,
    Store::Gog,
    Store::Epic,
    Store::Itch,
    Store::Ea,
    Store::Ubisoft,
    Store::Battlenet,
    Store::Xbox,
    Store::Amazon,
    Store::Manual,
    Store::Depot,
    Store::Plugin,
];

/// Descriptive metadata. Every field is optional: sources fill what they know.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct GameMetadata {
    pub description: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_year: Option<i32>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
}

/// How Windows games run on Linux.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum Runner {
    Native,
    Wine,
    Proton {
        /// Folder name of the Proton build, for example `GE-Proton10-4`.
        version: String,
    },
}
