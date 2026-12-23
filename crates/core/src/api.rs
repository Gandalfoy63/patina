//! Depot API wire types.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::manifest::{LaunchManifest, SetupManifest};
use crate::platform::Platform;
use crate::system::SystemFileKind;

/// The mDNS service a Depot in LAN mode announces.
pub const DEPOT_MDNS_SERVICE: &str = "_patina-depot._tcp.local.";
/// TXT key holding the SHA-256 fingerprint of the Depot's certificate, so a
/// launcher finds its own Depot again after an address change.
pub const DEPOT_MDNS_FINGERPRINT_KEY: &str = "fp";

/// Stable, machine-readable error codes returned by the Depot API.
///
/// The launcher branches on the code, never on the message text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ApiErrorCode {
    /// No such endpoint or object, or the key may not see it.
    NotFound,
    /// No credentials, or a key or session that is unknown, revoked or expired.
    Unauthorized,
    /// Signed in, but the request is refused (a missing CSRF token, a
    /// disabled account, or an address outside the access mode).
    Forbidden,
    /// The request body or a parameter is not valid. The message says which.
    InvalidInput,
    /// The change clashes with existing data, such as a taken username.
    Conflict,
    /// Too many attempts. Retry after the `Retry-After` header.
    RateLimited,
    /// The key used its download allowance for now (`MeResponse.quota`).
    QuotaReached,
    /// The person used their space for shared emulator data (shader caches).
    SharingAllowanceReached,
    /// The Depot's disk is almost full: uploads wait until the owner frees space.
    StorageFull,
    /// The Depot failed. Details are in the Depot log only.
    Internal,
}

/// Body of every error response from the Depot API.
///
/// The message is written for the person using the launcher. It never holds
/// a file path, SQL, or a stack trace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ApiErrorBody {
    pub code: ApiErrorCode,
    pub message: String,
}

/// How the Depot is reachable, chosen in its settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AccessMode {
    /// Private network addresses only, announced by mDNS.
    Lan,
    /// Tailnet addresses only.
    Tailscale,
    /// Any address, with stricter limits. Needs a real certificate or proxy.
    Public,
}

/// `GET /api/v1/me`: who the key belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MeResponse {
    pub username: String,
    pub display_name: String,
    pub depot_name: String,
    pub depot_version: String,
    /// The key's download allowance, when the owner set one.
    #[serde(default)]
    pub quota: Option<QuotaUsage>,
}

/// The window a download allowance counts over: the last 24 hours, or the
/// last 30 days.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum QuotaPeriod {
    Day,
    Month,
}

impl QuotaPeriod {
    pub const fn window_seconds(self) -> i64 {
        match self {
            Self::Day => 24 * 60 * 60,
            Self::Month => 30 * 24 * 60 * 60,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Month => "month",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "day" => Some(Self::Day),
            "month" => Some(Self::Month),
            _ => None,
        }
    }
}

/// Smallest and largest allowance the owner can set.
pub const MIN_QUOTA_BYTES: i64 = 1024 * 1024;
pub const MAX_QUOTA_BYTES: i64 = 1 << 50;

/// Bytes a key may download in a period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KeyQuota {
    #[ts(type = "number")]
    pub bytes: i64,
    pub period: QuotaPeriod,
}

impl KeyQuota {
    pub fn is_valid(&self) -> bool {
        (MIN_QUOTA_BYTES..=MAX_QUOTA_BYTES).contains(&self.bytes)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QuotaUsage {
    pub quota: KeyQuota,
    /// Downloaded in the current window.
    #[ts(type = "number")]
    pub used_bytes: i64,
}

/// `PUT /api/v1/admin/keys/{id}/quota`; `None` removes the allowance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct KeyQuotaUpdate {
    pub quota: Option<KeyQuota>,
}

/// `POST /api/v1/admin/session`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// The signed-in owner. Every change request sends `csrf_token` back in the
/// `X-CSRF-Token` header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminSession {
    pub username: String,
    pub csrf_token: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClientKeySummary {
    #[ts(type = "number")]
    pub id: i64,
    pub label: String,
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number | null")]
    pub last_seen_at: Option<i64>,
    #[ts(type = "number | null")]
    pub revoked_at: Option<i64>,
    /// The owner can turn chat off for one key.
    #[serde(default = "can_chat_by_default")]
    pub can_chat: bool,
    #[serde(default)]
    pub quota: Option<KeyQuota>,
    /// Downloaded in the quota window, or in 30 days without a quota.
    #[serde(default)]
    #[ts(type = "number")]
    pub used_bytes: i64,
}

fn can_chat_by_default() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotUser {
    #[ts(type = "number")]
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub is_disabled: bool,
    #[ts(type = "number")]
    pub created_at: i64,
    pub keys: Vec<ClientKeySummary>,
    /// When false, the user sees only `game_ids`.
    pub can_see_all_games: bool,
    pub game_ids: Vec<String>,
    /// Their launchers show the Depot's health alerts.
    #[serde(default)]
    pub receives_alerts: bool,
    /// Unix seconds; they cannot send messages before then.
    #[serde(default)]
    #[ts(type = "number | null")]
    pub chat_muted_until: Option<i64>,
    /// The Discord account that signs this person in, by its Discord name.
    #[serde(default)]
    pub discord_name: Option<String>,
}

/// `PUT /api/v1/admin/users/{id}/access`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UserAccessRequest {
    pub can_see_all_games: bool,
    pub game_ids: Vec<String>,
}

/// `POST /api/v1/admin/users`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateUserRequest {
    pub username: String,
    pub display_name: String,
}

/// `PATCH /api/v1/admin/users/{id}`. Absent fields are left as they are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateUserRequest {
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub is_disabled: Option<bool>,
    #[serde(default)]
    pub receives_alerts: Option<bool>,
    /// Mutes their chat for this many hours from now; 0 unmutes.
    #[serde(default)]
    pub mute_chat_hours: Option<u32>,
}

/// `POST /api/v1/admin/users/{id}/keys`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreateKeyRequest {
    pub label: String,
}

/// A new key, shown once. The Depot keeps only its hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CreatedKey {
    pub key: ClientKeySummary,
    /// The key itself, a UUIDv4.
    pub secret: String,
    /// `patina://depot/link?url=...&key=...[&fingerprint=...]`
    pub link: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotSettings {
    pub name: String,
    pub access_mode: AccessMode,
    /// The access mode in use until the Depot restarts.
    pub running_access_mode: AccessMode,
}

/// `PUT /api/v1/admin/settings`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateSettingsRequest {
    pub name: String,
    pub access_mode: AccessMode,
}

/// A game a launcher may download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotGame {
    /// The game across its builds. Also the id in its `.patina/game.json`.
    pub id: String,
    /// The build this entry describes: the newest one, unless another was asked for.
    #[serde(default)]
    pub build_id: String,
    pub title: String,
    pub platform: Platform,
    /// File format, or for PC games the store folder (`native`, `gog`).
    pub format: String,
    pub version: Option<String>,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub file_count: u32,
    pub has_setup: bool,
    #[ts(type = "number")]
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotGameFile {
    /// Relative to the game folder, `/` separated.
    pub path: String,
    #[ts(type = "number")]
    pub size_bytes: i64,
    /// Lowercase hex BLAKE3 of the whole file.
    pub blake3: String,
}

/// `GET /api/v1/games/{id}`: everything needed to download and install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotGameDetail {
    pub game: DepotGame,
    pub files: Vec<DepotGameFile>,
    pub launch: LaunchManifest,
    pub setup: Option<SetupManifest>,
    /// Every build the key may download, newest first.
    #[serde(default)]
    pub builds: Vec<DepotBuild>,
}

/// One build of a game: its own folder of files on the Depot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotBuild {
    pub id: String,
    pub version: Option<String>,
    #[ts(type = "number")]
    pub size_bytes: i64,
    #[ts(type = "number")]
    pub added_at: i64,
    /// The build launchers install and update to.
    pub is_current: bool,
}

/// `GET /api/v1/tools`: what the owner put in the tools folder. Everyone
/// with a key can download it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotTool {
    pub id: String,
    /// The file or folder name.
    pub name: String,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub file_count: u32,
    #[ts(type = "number")]
    pub updated_at: i64,
}

/// `GET /api/v1/tools/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotToolDetail {
    pub tool: DepotTool,
    pub files: Vec<DepotGameFile>,
}

/// `GET /api/v1/system-files`: system files the key may download. A person
/// gets a platform's system files when they can see one of its games.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotSystemFile {
    pub id: String,
    pub kind: SystemFileKind,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub file_count: u32,
    #[ts(type = "number")]
    pub updated_at: i64,
}

/// `GET /api/v1/system-files/{id}`: the files, with their checksums.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotSystemFileDetail {
    pub system_file: DepotSystemFile,
    pub files: Vec<DepotGameFile>,
}

/// `GET /api/v1/admin/system-files`: what the owner provides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminSystemFile {
    pub id: String,
    pub kind: SystemFileKind,
    /// Storage path and folder, for the owner only.
    pub location: String,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub file_count: u32,
    /// False while files wait to be checksummed; players cannot download it yet.
    pub is_hashed: bool,
    pub is_missing: bool,
}

/// `POST /api/v1/games/{id}/setup-reports`: the steps a player completed
/// from the fallback checklist, sent to the owner for review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupReportRequest {
    pub setup: SetupManifest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GameStatus {
    /// Found by a scan; the owner confirms it before anyone sees it.
    Review,
    Ready,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MatchKind {
    /// The file's hash is in a No-Intro or Redump DAT.
    Hash,
    /// From a `.patina/game.json` or confirmed by the owner.
    Manual,
    /// Guessed from the file or folder name.
    Title,
}

/// A game as the owner sees it in the admin UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AdminGame {
    pub id: String,
    pub title: String,
    pub platform: Platform,
    pub format: String,
    pub version: Option<String>,
    pub status: GameStatus,
    pub match_kind: MatchKind,
    pub is_missing: bool,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub file_count: u32,
    pub hashed_count: u32,
    pub executable: Option<String>,
    pub arguments: Vec<String>,
    pub setup: Option<SetupManifest>,
    /// Where the game is, for the owner: storage path and folder inside it.
    pub location: String,
    #[ts(type = "number")]
    pub added_at: i64,
    /// The game this build belongs to; access is given per game.
    pub family_id: String,
    /// How many builds the game has, this one included.
    pub build_count: u32,
    /// The build launchers get: the newest one ready to download, else the
    /// newest one.
    pub is_current_build: bool,
    #[serde(default)]
    pub art: GameArt,
}

/// The pictures the Depot found for a game, served by
/// `GET /api/v1/admin/games/{id}/art/{kind}`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameArt {
    pub has_cover: bool,
    pub has_hero: bool,
    pub has_logo: bool,
    /// Changes when the pictures do, to load them again.
    #[ts(type = "number")]
    pub changed_at: i64,
}

/// `PATCH /api/v1/admin/games/{id}`. Absent fields are left as they are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateGameRequest {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
    /// Relative to the game folder; an empty string clears it.
    #[serde(default)]
    pub executable: Option<String>,
    #[serde(default)]
    pub arguments: Option<Vec<String>>,
    /// `{"steps": []}` clears the setup.
    #[serde(default)]
    pub setup: Option<SetupManifest>,
    #[serde(default)]
    pub status: Option<GameStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExecutableCandidate {
    pub path: String,
    #[ts(type = "number")]
    pub size_bytes: i64,
    /// Higher is likelier. The first candidate is the suggestion.
    pub score: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StorageHealth {
    pub path: String,
    pub is_available: bool,
    #[ts(type = "number | null")]
    pub free_bytes: Option<i64>,
    #[ts(type = "number | null")]
    pub total_bytes: Option<i64>,
}

/// `GET /api/v1/admin/storage`: where the space goes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StorageReport {
    pub paths: Vec<StoragePathUsage>,
    pub platforms: Vec<PlatformUsage>,
    /// Largest games first, at most `STORAGE_REPORT_GAMES`.
    pub games: Vec<GameUsage>,
    /// Identical files kept more than once, most space first.
    pub duplicates: Vec<DuplicateFile>,
    /// Space the duplicates take beyond one copy each.
    #[ts(type = "number")]
    pub duplicate_bytes: i64,
}

pub const STORAGE_REPORT_GAMES: usize = 25;
pub const STORAGE_REPORT_DUPLICATES: usize = 50;
/// Smaller identical files (readmes, shared runtimes) are not worth listing.
pub const MIN_DUPLICATE_BYTES: i64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StoragePathUsage {
    pub health: StorageHealth,
    /// Game files the Depot keeps there.
    #[ts(type = "number")]
    pub game_bytes: i64,
    pub game_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlatformUsage {
    pub platform: Platform,
    #[ts(type = "number")]
    pub bytes: i64,
    pub game_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameUsage {
    pub game_id: String,
    pub title: String,
    pub platform: Platform,
    pub version: Option<String>,
    #[ts(type = "number")]
    pub bytes: i64,
}

/// One file content stored in several places.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DuplicateFile {
    pub blake3: String,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub copies: Vec<DuplicateCopy>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DuplicateCopy {
    pub game_id: String,
    pub title: String,
    pub version: Option<String>,
    /// Inside the game folder.
    pub path: String,
}

/// `GET /api/v1/admin/library`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LibraryStatus {
    pub is_scanning: bool,
    #[ts(type = "number | null")]
    pub last_scan_at: Option<i64>,
    pub files_to_hash: u32,
    pub storage: Vec<StorageHealth>,
    /// Folders or files the last scan could not read.
    pub failures: Vec<String>,
}

/// A checklist a player sent back, waiting for the owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupReport {
    #[ts(type = "number")]
    pub id: i64,
    pub game_id: String,
    pub game_title: String,
    pub username: Option<String>,
    pub setup: SetupManifest,
    #[ts(type = "number")]
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UserActivity {
    #[ts(type = "number")]
    pub user_id: i64,
    pub username: String,
    pub display_name: String,
    #[ts(type = "number | null")]
    pub last_seen_at: Option<i64>,
    pub downloads_30_days: u32,
    #[ts(type = "number")]
    pub bytes_30_days: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PopularGame {
    pub game_id: String,
    pub title: String,
    pub platform: Platform,
    /// People who downloaded at least one file of it in 30 days.
    pub downloaders: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PendingWork {
    pub games_to_review: u32,
    pub games_without_executable: u32,
    pub games_without_setup: u32,
    pub setup_reports: u32,
    /// Requests waiting for the owner to approve or decline.
    #[serde(default)]
    pub requests_to_approve: u32,
    /// Chat messages people reported.
    #[serde(default)]
    pub chat_reports: u32,
    /// Discord accounts waiting for the owner to let them in.
    #[serde(default)]
    pub discord_requests: u32,
}

/// `GET /api/v1/admin/dashboard`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Dashboard {
    pub users: Vec<UserActivity>,
    pub popular: Vec<PopularGame>,
    pub pending: PendingWork,
    pub library: LibraryStatus,
    pub game_count: u32,
    #[ts(type = "number")]
    pub library_bytes: i64,
    /// Problems that need the owner, newest first. They clear themselves
    /// once fixed.
    pub alerts: Vec<HealthAlert>,
    pub backup: BackupStatus,
}

/// `GET /api/v1/admin/imports`: what waits in the import inbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportInbox {
    /// False when `PATINA_DEPOT_IMPORT_DIR` is not set.
    pub is_enabled: bool,
    /// Largest upload, and largest unpacked archive, in bytes.
    #[ts(type = "number")]
    pub max_bytes: i64,
    pub items: Vec<ImportItem>,
    /// A tools folder is set, so an item can be imported as a tool.
    #[serde(default)]
    pub has_tools_folder: bool,
    /// A finished downloads folder is set.
    #[serde(default)]
    pub has_finished_folder: bool,
    /// Platforms an import can go to, with the formats each one takes.
    pub platforms: Vec<ImportPlatform>,
    /// System files an import can be instead of a game, with their platform.
    pub system_kinds: Vec<ImportSystemKind>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportSystemKind {
    pub kind: SystemFileKind,
    pub platform: Platform,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportPlatform {
    pub platform: Platform,
    pub formats: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportItem {
    /// File or folder name in the inbox.
    pub name: String,
    #[ts(type = "number")]
    pub size_bytes: i64,
    pub is_folder: bool,
    pub is_archive: bool,
    pub guess: ImportGuess,
    pub state: ImportState,
    #[serde(default)]
    pub origin: ImportOrigin,
    /// Games with a name like this item's, the closest first.
    #[serde(default)]
    pub matches: Vec<RecognisedGame>,
}

/// Where a waiting item is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ImportOrigin {
    /// Uploaded, or dropped in the inbox folder.
    #[default]
    Inbox,
    /// In the folder of another program's finished downloads.
    Finished,
}

/// A game an outside service knows, found by an item's name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecognisedGame {
    /// The game's name as the service writes it.
    pub title: String,
    /// The item's name is this game's name, and no other game has it.
    pub is_certain: bool,
}

/// What the Depot makes of an item; the owner confirms or corrects it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportGuess {
    pub title: String,
    pub platform: Option<Platform>,
    pub format: Option<String>,
    /// From the name: `Patina Quest v1.2`, `(Rev 1)`.
    pub version: Option<String>,
    /// Set when the item looks like system files rather than a game.
    pub system_kind: Option<SystemFileKind>,
    /// The file's hash is in a No-Intro or Redump DAT, which gave the title.
    pub is_verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ImportState {
    Waiting,
    Importing,
    /// The reason is written for the owner and never holds a path.
    Failed {
        reason: String,
    },
}

/// `POST /api/v1/admin/imports/files/{name}/import`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportRequest {
    pub title: String,
    pub platform: Platform,
    /// One of the platform's formats; `native` for PC games. Ignored for
    /// system files.
    pub format: String,
    /// Set when the item is system files (keys, firmware, BIOS) rather than
    /// a game. Its platform must be the kind's platform.
    #[serde(default)]
    pub system_kind: Option<SystemFileKind>,
    /// Keeps the item as it is in the tools folder. The other fields are
    /// then ignored.
    #[serde(default)]
    pub is_tool: bool,
    /// The build's version. A game already on the Depot with another
    /// version gets this as a new build.
    #[serde(default)]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AlertKind {
    /// A disk holding games or the Depot's data is almost full.
    DiskLow,
    /// A storage path cannot be read.
    StorageUnavailable,
    /// The last library scan could not read some files or folders.
    ScanFailed,
    /// The last scheduled backup failed.
    BackupFailed,
    /// An item in the import inbox could not be imported; the subject is its name.
    ImportFailed,
    /// A search source (Prowlarr or a Torznab feed) did not answer; the
    /// subject is its host name.
    SearchUnavailable,
    /// The download client (qBittorrent) did not answer or refused the login.
    DownloaderUnavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HealthAlert {
    #[ts(type = "number")]
    pub id: i64,
    pub kind: AlertKind,
    /// What the alert is about, such as a storage path; empty when general.
    pub subject: String,
    #[ts(type = "number")]
    pub raised_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BackupStatus {
    /// False when no backup folder is configured.
    pub is_enabled: bool,
    #[ts(type = "number | null")]
    pub last_backup_at: Option<i64>,
    pub interval_hours: u32,
    pub keep: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_body_uses_snake_case_codes() {
        let body = ApiErrorBody {
            code: ApiErrorCode::NotFound,
            message: "No such endpoint.".to_owned(),
        };

        let json = serde_json::to_string(&body).expect("error body serializes");

        assert_eq!(
            json,
            r#"{"code":"not_found","message":"No such endpoint."}"#
        );
    }
}

/// A thumbs up or down on something people share (modpacks, emulator
/// settings); `None` takes the viewer's rating back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Rating {
    pub is_positive: Option<bool>,
}
