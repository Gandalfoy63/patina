//! Searching and downloading approved requests: what the owner sees of
//! the Depot's search sources, its download client and the releases found.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::platform::Platform;

/// Why a release was turned down. Shown to the owner next to the release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReleaseRejection {
    /// Another game: a sequel, a subtitle or a remaster the request did not name.
    DifferentGame,
    WrongPlatform,
    UpdateOnly,
    DlcOnly,
    Trainer,
    /// A crack, fix, unlocker or key generator without the game.
    CrackOnly,
    /// A soundtrack, artbook, guide or wallpaper pack.
    NotAGame,
    Video,
    /// A ROM set or several games in one.
    Pack,
    /// A macOS, Linux, Android or iOS build.
    WrongOperatingSystem,
    /// Only in languages the owner did not choose.
    ForeignLanguage,
    /// An executable name, a password or another sign of a fake.
    Suspicious,
    TooSmall,
    TooLarge,
    NoSeeders,
    /// It failed before and is not tried again.
    Blocked,
}

/// `POST /api/v1/admin/requests/magnet`: the owner's own download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AddMagnet {
    pub magnet: String,
    pub title: String,
    pub platform: Platform,
}

/// A release found for a request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReleaseCandidate {
    #[ts(type = "number")]
    pub id: i64,
    pub title: String,
    /// The indexer or feed that listed it.
    pub source: String,
    #[ts(type = "number | null")]
    pub size_bytes: Option<i64>,
    pub seeders: Option<u32>,
    #[ts(type = "number | null")]
    pub published_at: Option<i64>,
    /// Higher is better. Only meaningful among releases without rejections.
    pub score: i32,
    pub rejections: Vec<ReleaseRejection>,
    /// The release the Depot sent to the download client.
    pub is_grabbed: bool,
}

/// `POST /api/v1/admin/requests/{id}/grab`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GrabRelease {
    #[ts(type = "number")]
    pub release_id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SourceKind {
    Prowlarr,
    Torznab,
}

/// One search source, without its address or key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SearchSourceStatus {
    pub kind: SourceKind,
    /// The host name only.
    pub name: String,
    pub uses_flaresolverr: bool,
    /// `None` until first used.
    pub is_reachable: Option<bool>,
}

/// `GET /api/v1/admin/acquisition`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AcquisitionStatus {
    /// Search sources, a download client and an import folder are all set.
    pub is_enabled: bool,
    pub sources: Vec<SearchSourceStatus>,
    pub has_download_client: bool,
    pub is_download_client_reachable: Option<bool>,
    pub download_client_version: Option<String>,
    pub has_import_folder: bool,
}

/// Searching happens only after the owner approves; these explain where a
/// request is between `searching` and `ready`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AcquisitionNote {
    /// Every release found was rejected, or none was found. Searched again later.
    NoMatch,
    /// The download failed; the release is blocked and another is searched.
    DownloadFailed,
    /// The download finished but could not be imported: it waits in Imports.
    ImportFailed,
    /// Imported and waiting for the owner's review before it is ready.
    WaitingForReview,
}
