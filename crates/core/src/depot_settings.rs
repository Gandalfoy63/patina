//! The Depot's settings, diagnostics and guided setup, as the admin page
//! edits and shows them. Owner only, except [`OwnerStatus`].
//!
//! A secret (key, password, token, feed address) goes one way: the page can
//! set, replace, clear or test it, and nothing here ever carries it back.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::api::ApiErrorCode;

/// `GET /api/v1/admin/owner`: whether someone can sign in yet. The only
/// thing the Depot says about its owner without a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OwnerStatus {
    pub has_owner: bool,
}

/// The section of the Settings page a setting is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SettingGroup {
    General,
    Access,
    /// Library and storage.
    Library,
    /// Imports and downloads.
    Imports,
    /// Metadata and stores.
    Metadata,
    Discord,
    Backups,
    Advanced,
}

/// What a value looks like, so the page picks the right field. Every value
/// travels as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SettingKind {
    Text,
    /// `https://...`, or `http://...` for a service on the owner's network.
    WebAddress,
    /// An IP address.
    IpAddress,
    /// An absolute path on the Depot's machine or in its container.
    Folder,
    /// Absolute paths, one per line.
    FolderList,
    /// A whole number from `min` to `max`.
    Number,
    /// `true` or `false`.
    Switch,
    /// `remote folder=local folder`.
    PathMap,
    /// `error`, `warn`, `info`, `debug`, `trace` or a tracing filter.
    LogLevel,
    /// Write only.
    Secret,
    /// Write only, one per line.
    SecretList,
}

/// Where the value in use comes from. A value saved in the page wins over
/// the environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SettingSource {
    /// Saved in the page.
    Settings,
    /// The server's environment, or a file it names.
    Environment,
    /// Not set: the default applies, or the feature is off.
    None,
}

/// An outside service the page can test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SettingService {
    Igdb,
    SteamGridDb,
    Steam,
    RetroAchievements,
    Modio,
    Itad,
    ScreenScraper,
    Prowlarr,
    Torznab,
    FlareSolverr,
    Qbittorrent,
    Discord,
}

impl SettingService {
    pub const ALL: [Self; 12] = [
        Self::Igdb,
        Self::SteamGridDb,
        Self::Steam,
        Self::RetroAchievements,
        Self::Modio,
        Self::Itad,
        Self::ScreenScraper,
        Self::Prowlarr,
        Self::Torznab,
        Self::FlareSolverr,
        Self::Qbittorrent,
        Self::Discord,
    ];

    /// As in URLs and JSON.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Igdb => "igdb",
            Self::SteamGridDb => "steamgriddb",
            Self::Steam => "steam",
            Self::RetroAchievements => "retroachievements",
            Self::Modio => "modio",
            Self::Itad => "itad",
            Self::ScreenScraper => "screenscraper",
            Self::Prowlarr => "prowlarr",
            Self::Torznab => "torznab",
            Self::FlareSolverr => "flaresolverr",
            Self::Qbittorrent => "qbittorrent",
            Self::Discord => "discord",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|service| service.as_str() == text)
    }

    /// The service's own name, the same in every language.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Igdb => "IGDB",
            Self::SteamGridDb => "SteamGridDB",
            Self::Steam => "Steam",
            Self::RetroAchievements => "RetroAchievements",
            Self::Modio => "mod.io",
            Self::Itad => "IsThereAnyDeal",
            Self::ScreenScraper => "ScreenScraper",
            Self::Prowlarr => "Prowlarr",
            Self::Torznab => "Torznab",
            Self::FlareSolverr => "FlareSolverr",
            Self::Qbittorrent => "qBittorrent",
            Self::Discord => "Discord",
        }
    }
}

/// One setting. Texts are in the language of the request's
/// `Accept-Language`, English or French.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingField {
    /// Stable, such as `public_url`.
    pub name: String,
    pub group: SettingGroup,
    /// The service it belongs to, for the ones the page can test.
    pub service: Option<SettingService>,
    pub kind: SettingKind,
    pub label: String,
    /// One line of help.
    pub help: String,
    /// The value in use once the Depot restarts. Always `null` for a secret:
    /// `is_set` says whether there is one.
    pub value: Option<String>,
    pub is_set: bool,
    pub source: SettingSource,
    /// Clearing a saved value goes back to the environment's.
    pub has_environment_value: bool,
    /// The variable that sets it from the environment.
    pub environment_variable: String,
    /// What applies when nothing is set.
    pub default_value: Option<String>,
    /// For a number.
    pub min: Option<u32>,
    pub max: Option<u32>,
    /// Differs from what the running Depot uses.
    pub needs_restart: bool,
    /// A saved secret the Depot can no longer decrypt: it counts as not set
    /// until it is typed again.
    pub is_unreadable: bool,
}

/// Set by the container or the command that starts the Depot; shown only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LayoutField {
    /// Stable, such as `data_dir`.
    pub name: String,
    pub label: String,
    /// Why it cannot change here.
    pub reason: String,
    pub value: Option<String>,
    pub environment_variable: String,
}

/// How to set up a service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingServiceInfo {
    pub service: SettingService,
    /// The service's own name.
    pub name: String,
    /// What the Depot does with it, in one line.
    pub purpose: String,
    /// How to get the key or address, in order.
    pub steps: Vec<String>,
    /// The official page the steps talk about.
    pub url: String,
    /// Every value it needs is there, saved or from the environment.
    pub is_configured: bool,
}

/// `GET /api/v1/admin/settings/values`, and the answer to every change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsView {
    /// In the order the page shows them.
    pub settings: Vec<SettingField>,
    pub layout: Vec<LayoutField>,
    pub services: Vec<SettingServiceInfo>,
    /// The redirect to add in the Discord developer portal for signing in
    /// with Discord; `null` until there is a public address.
    pub discord_redirect_url: Option<String>,
    /// At least one change waits for a restart.
    pub needs_restart: bool,
}

/// A machine that passed on a request for someone else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeenProxy {
    /// What `trusted_proxy` has to be for the Depot to answer it.
    pub address: String,
    /// The last time, in Unix seconds.
    pub seen_at: i64,
}

/// `GET /api/v1/admin/settings/proxies`: helps choose the trusted proxy.
/// Only addresses of private networks are listed. Any device there can claim
/// to be a proxy, so the owner decides.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProxiesView {
    /// Newest first, since the Depot's process started.
    pub seen: Vec<SeenProxy>,
    /// The proxy this very request came through.
    pub this_page: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingChange {
    pub name: String,
    /// `null` or blank clears the saved value.
    pub value: Option<String>,
}

/// The value may be a secret: never printed.
impl std::fmt::Debug for SettingChange {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SettingChange")
            .field("name", &self.name)
            .field("has_value", &self.value.is_some())
            .finish()
    }
}

/// `PUT /api/v1/admin/settings/values`: all of them or none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateSettingValues {
    pub changes: Vec<SettingChange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SettingProblemReason {
    /// Something else that is set needs it.
    Missing,
    /// Not what this setting takes.
    Invalid,
    /// Set together with a value that replaces it.
    Conflict,
    /// A saved secret would go to an address it was not saved for: it has to
    /// be typed again with that address.
    TypeAgain,
}

/// What is wrong with one setting. Never holds the value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingProblem {
    /// The setting's name, for the message beside its field.
    pub name: String,
    pub reason: SettingProblemReason,
    /// What is expected, in the request's language.
    pub message: String,
}

/// The `422` body of a refused change or test: an `ApiErrorBody` with the
/// problems, one per field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SettingsErrorBody {
    pub code: ApiErrorCode,
    pub message: String,
    pub problems: Vec<SettingProblem>,
}

/// `POST /api/v1/admin/settings/services/{service}/test`. Values typed but
/// not saved yet take the place of the saved ones, for this test only. An
/// empty list tests what is saved.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TestServiceRequest {
    #[serde(default)]
    pub values: Vec<SettingChange>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TestOutcome {
    Works,
    /// The service refused the key, password or token.
    Refused,
    /// No answer, or the service is down or busy.
    Unreachable,
    NotConfigured,
    /// Something answered, but not this service.
    Unexpected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ServiceTestResult {
    pub service: SettingService,
    pub outcome: TestOutcome,
    /// One sentence that says what to do.
    pub message: String,
    /// The service's version, when it tells it.
    pub version: Option<String>,
}

/// `GET /api/v1/admin/run`: this start of the Depot, and what a restart
/// would interrupt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotRun {
    /// Goes up by one at each restart from the page: a higher number means
    /// the restart is done.
    pub number: u32,
    #[ts(type = "number")]
    pub started_at: i64,
    pub version: String,
    /// A saved change waits for a restart.
    pub needs_restart: bool,
    /// Files launchers are downloading now; a restart interrupts them, and
    /// launchers go on afterwards.
    pub active_downloads: u32,
    /// Imports and uploads running now; a restart waits for the imports and
    /// interrupts the uploads.
    pub active_imports: u32,
    pub active_uploads: u32,
    /// A restart was asked for and waits for running imports.
    pub is_restarting: bool,
    /// The access mode or proxy changed: unless the owner uses the page
    /// before then (Unix seconds), the Depot goes back to what worked.
    #[ts(type = "number | null")]
    pub confirm_before: Option<i64>,
}

/// `POST /api/v1/admin/restart`. Answers `409 conflict` while a download,
/// upload or import runs, unless `even_if_busy`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RestartRequest {
    #[serde(default)]
    pub even_if_busy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CheckState {
    Ok,
    Warning,
    Problem,
}

/// What a check is about, for its icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CheckArea {
    Start,
    Version,
    Database,
    DataFolder,
    Storage,
    Import,
    Backup,
    DiskSpace,
    PublicAddress,
    AccessMode,
    Clock,
    Secrets,
    Environment,
    Service,
    DiscordBot,
    WakeOnLan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CheckDetail {
    pub label: String,
    pub value: String,
}

/// One check, in the request's language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiagnosticCheck {
    /// Unique in the list and the same on every run.
    pub id: String,
    pub area: CheckArea,
    pub state: CheckState,
    /// The finding, stable, such as `storage_missing`.
    pub code: String,
    pub title: String,
    /// What it means.
    pub summary: String,
    /// How to fix it; `null` when there is nothing to fix.
    pub fix: Option<String>,
    pub details: Vec<CheckDetail>,
}

/// `GET /api/v1/admin/diagnostics`: the last run, made now if there is none.
/// `POST` runs the checks again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiagnosticsReport {
    #[ts(type = "number")]
    pub checked_at: i64,
    /// The worst state of all checks.
    pub state: CheckState,
    /// Problems first, then warnings.
    pub checks: Vec<DiagnosticCheck>,
}

/// `GET /api/v1/admin/diagnostics/report`: plain text to paste in a bug
/// report. Holds no secret, username, token or public address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DiagnosticsText {
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LogLevel {
    Warning,
    Error,
}

/// `GET /api/v1/admin/diagnostics/log`: recent warnings and errors, newest
/// first, kept in memory only. Secrets are removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LogLine {
    #[ts(type = "number")]
    pub id: u64,
    #[ts(type = "number")]
    pub at: i64,
    pub level: LogLevel,
    /// The part of the Depot it comes from.
    pub source: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ChecklistStep {
    /// The address launchers use is set and other machines can use it.
    PublicAddress,
    /// A storage folder holds at least one game.
    Games,
    Backups,
    /// At least one person has a key.
    People,
    /// At least one optional service is set.
    Services,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChecklistStepStatus {
    pub step: ChecklistStep,
    pub is_done: bool,
    pub is_optional: bool,
}

/// `GET /api/v1/admin/setup`: the checklist for a new Depot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupChecklist {
    pub steps: Vec<ChecklistStepStatus>,
    /// A folder for games is chosen, whether there are games in it or not.
    pub has_storage_folder: bool,
    /// Every step that is not optional is done.
    pub is_done: bool,
    /// The owner hid it.
    pub is_hidden: bool,
}

/// `PUT /api/v1/admin/setup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UpdateSetup {
    pub is_hidden: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services_have_one_spelling() {
        for service in SettingService::ALL {
            assert_eq!(
                serde_json::to_value(service).unwrap(),
                serde_json::Value::from(service.as_str())
            );
            assert_eq!(SettingService::parse(service.as_str()), Some(service));
        }
        assert_eq!(SettingService::parse("IGDB"), None);
    }

    #[test]
    fn a_change_never_prints_its_value() {
        let change = SettingChange {
            name: "steam_api_key".to_owned(),
            value: Some("fake-steam-key".to_owned()),
        };
        assert!(!format!("{change:?}").contains("fake-steam-key"));
    }
}
