//! What the Depot knows about the games of its library: found by itself at
//! the services it can ask, or typed by the owner.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::api::GameArt;
use crate::platform::Platform;

/// A text in the languages the service has it in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct LocalText {
    pub en: Option<String>,
    pub fr: Option<String>,
}

impl LocalText {
    pub fn is_empty(&self) -> bool {
        self.en.is_none() && self.fr.is_none()
    }
}

/// Names, such as genres, in the languages the service has them in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct LocalNames {
    pub en: Vec<String>,
    pub fr: Vec<String>,
}

impl LocalNames {
    pub fn is_empty(&self) -> bool {
        self.en.is_empty() && self.fr.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AgeRating {
    /// `ESRB`, `PEGI` or `USK`.
    pub board: String,
    /// As the board writes it: `T`, `16`.
    pub rating: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MetadataService {
    Steam,
    Igdb,
    /// Pictures and a name only.
    Steamgriddb,
}

/// A game's id at a service. For Steam it is the app id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ServiceId {
    pub service: MetadataService,
    #[ts(type = "number")]
    pub id: u64,
}

/// A game described. Every part is optional: a service fills what it knows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct GameDetails {
    pub title: Option<String>,
    pub description: LocalText,
    pub genres: LocalNames,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    /// `2020-09-17`.
    pub release_date: Option<String>,
    /// Critics' score out of 100.
    pub rating: Option<u8>,
    pub age_ratings: Vec<AgeRating>,
    /// Every service this game is known at, the one that recognised it first.
    pub ids: Vec<ServiceId>,
}

/// `GET /api/v1/games/{id}/metadata`: what launchers show, the owner's own
/// values over the found ones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotGameMetadata {
    pub details: GameDetails,
    /// Pictures served by `GET /api/v1/games/{id}/art/{kind}`.
    pub art: GameArt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MetadataState {
    /// Not looked up yet.
    Waiting,
    Recognised,
    /// No service knows it for certain, or the owner said none is right.
    Unrecognised,
    /// A service did not answer; it is asked again at `next_try_at`.
    Failed,
}

/// A game with a name like the one looked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MetadataMatch {
    pub service: MetadataService,
    #[ts(type = "number")]
    pub id: u64,
    /// As the service writes it.
    pub title: String,
    pub release_year: Option<i32>,
    /// The same name, whatever its year.
    pub is_same_name: bool,
}

/// What the owner typed. A missing value shows the found one; a scan never
/// changes these.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct OwnGameDetails {
    pub title: Option<String>,
    /// Only the languages typed.
    pub description: LocalText,
    pub genres: Option<LocalNames>,
    pub developers: Option<Vec<String>>,
    pub publishers: Option<Vec<String>>,
    /// `2020-09-17`.
    pub release_date: Option<String>,
}

/// `GET` and `PUT /api/v1/admin/games/{id}/metadata`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminGameMetadata {
    pub state: MetadataState,
    /// The owner chose the match, or said none is right.
    pub is_chosen: bool,
    /// What the services said, without the owner's own values.
    pub found: Option<GameDetails>,
    pub own: OwnGameDetails,
    /// What launchers get: `own` over `found`.
    pub shown: GameDetails,
    pub art: GameArt,
    /// The closest first.
    pub matches: Vec<MetadataMatch>,
    #[ts(type = "number | null")]
    pub looked_up_at: Option<i64>,
    /// When the services are asked again by themselves.
    #[ts(type = "number | null")]
    pub next_try_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum MetadataChoice {
    /// One of `matches`, from the game or from a search.
    Match {
        service: MetadataService,
        #[ts(type = "number")]
        id: u64,
        /// The match's title, as given.
        title: String,
    },
    /// None is right: no data and no pictures, and no more lookups.
    Nothing,
    /// Back to what the Depot finds by itself.
    Automatic,
}

/// `PUT /api/v1/admin/games/{id}/metadata`. Missing fields stay as they are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct UpdateGameMetadata {
    pub choice: Option<MetadataChoice>,
    /// Replaces every own value.
    pub own: Option<OwnGameDetails>,
}

/// `POST /api/v1/admin/metadata/scan`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct MetadataScan {
    /// Every game again, rather than only what is missing.
    pub is_whole: bool,
}

/// A game of the library no service knows for certain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UnrecognisedGame {
    /// Its newest build, as in `AdminGame.id`.
    pub id: String,
    pub title: String,
    pub platform: Platform,
}
