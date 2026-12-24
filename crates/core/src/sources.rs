//! Lookups at outside services that need an API key (section 8.7): IGDB,
//! SteamGridDB, Steam, RetroAchievements and mod.io.
//!
//! The Depot's owner sets the keys once in its config. Launchers then ask
//! the Depot, which makes the request and passes the service's answer on,
//! never the key. A launcher with its own key makes the same request
//! itself. Both build it here, so the list of possible requests is closed:
//! a client cannot make the Depot call anything else.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::platform::Platform;

pub const MAX_TEXT_CHARS: usize = 200;
const MAX_USER_CHARS: usize = 64;
const STEAM_ID_DIGITS: usize = 17;
/// The most games a series lookup lists.
pub const MAX_SERIES_GAMES: usize = 100;
const MODIO_RESULTS_PER_PAGE: &str = "20";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Service {
    Igdb,
    SteamGridDb,
    Steam,
    RetroAchievements,
    Modio,
}

impl Service {
    /// The service's API address. Request paths are added to it.
    pub fn api_url(self) -> &'static str {
        match self {
            Self::Igdb => "https://api.igdb.com/v4",
            Self::SteamGridDb => "https://www.steamgriddb.com/api/v2",
            Self::Steam => "https://api.steampowered.com",
            Self::RetroAchievements => "https://retroachievements.org/API",
            Self::Modio => "https://api.mod.io/v1",
        }
    }
}

/// `GET /api/v1/sources`: the services the Depot has keys for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(export)]
pub struct DepotSources {
    pub igdb: bool,
    pub steamgriddb: bool,
    pub steam: bool,
    pub retroachievements: bool,
    pub modio: bool,
}

impl DepotSources {
    pub fn has(&self, service: Service) -> bool {
        match service {
            Service::Igdb => self.igdb,
            Service::SteamGridDb => self.steamgriddb,
            Service::Steam => self.steam,
            Service::RetroAchievements => self.retroachievements,
            Service::Modio => self.modio,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtKind {
    Cover,
    Hero,
    Logo,
    Header,
    Icon,
}

/// Which game SteamGridDB images are for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtGame {
    SteamApp(u32),
    /// SteamGridDB's own id, from a search.
    Grid(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SteamLanguage {
    English,
    French,
}

/// `POST /api/v1/sources/lookup` body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SourceRequest {
    IgdbGame {
        title: String,
        platform: Platform,
    },
    IgdbSeries {
        name: String,
    },
    /// Everything that describes the games with a name like this one.
    IgdbDetails {
        title: String,
        platform: Platform,
    },
    /// The same for one game, by IGDB's own id.
    IgdbById {
        id: u64,
    },
    SteamGridSearch {
        title: String,
    },
    SteamGridImages {
        art: ArtKind,
        game: ArtGame,
    },
    /// A game's achievements.
    SteamSchema {
        app_id: u32,
        language: SteamLanguage,
    },
    /// What a player unlocked in a game.
    SteamUnlocks {
        steam_id: String,
        app_id: u32,
    },
    SteamOwned {
        steam_id: String,
    },
    /// A player's public name.
    SteamPlayer {
        steam_id: String,
    },
    /// Every ROM a console's achievements know.
    RetroHashes {
        console_id: u32,
    },
    RetroProgress {
        user: String,
        game_id: u64,
    },
    /// Someone's unlocks of the last 30 days.
    RetroRecent {
        user: String,
    },
    /// Whether a username exists.
    RetroUser {
        user: String,
    },
    ModioGames {
        query: String,
    },
    ModioGame {
        game_id: u64,
    },
    ModioMods {
        game_id: u64,
        query: Option<String>,
    },
    ModioMod {
        game_id: u64,
        mod_id: u64,
    },
    ModioFile {
        game_id: u64,
        mod_id: u64,
        file_id: u64,
    },
}

/// `POST /api/v1/sources/lookup` answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SourceAnswer {
    /// The Depot has no key for this service.
    NotConfigured,
    /// The service does not know it.
    NotFound,
    /// The Steam profile's game details are private.
    Private,
    /// The service refused the Depot's key.
    Refused,
    /// The service is busy or did not answer; try later.
    Unavailable,
    /// The service's answer as it came, JSON.
    Found { body: String },
}

/// The request to a service, without its key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    /// Starts with a slash; added to [`Service::api_url`].
    pub path: String,
    pub query: Vec<(&'static str, String)>,
    /// Sent with POST when set, else the request is a GET.
    pub body: Option<String>,
}

impl Upstream {
    fn get(path: impl Into<String>, query: Vec<(&'static str, String)>) -> Self {
        Self {
            path: path.into(),
            query,
            body: None,
        }
    }
}

fn is_text(text: &str) -> bool {
    !text.trim().is_empty()
        && text.chars().count() <= MAX_TEXT_CHARS
        && !text.chars().any(char::is_control)
}

/// A 64-bit Steam id: 17 digits.
pub fn is_steam_id(id: &str) -> bool {
    id.len() == STEAM_ID_DIGITS && id.bytes().all(|byte| byte.is_ascii_digit())
}

/// 30 days.
const RETRO_RECENT_MINUTES: &str = "43200";

/// A RetroAchievements username, or the ULID that can stand for it.
pub fn is_retro_user(user: &str) -> bool {
    !user.is_empty()
        && user.len() <= MAX_USER_CHARS
        && user
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

impl SourceRequest {
    pub fn service(&self) -> Service {
        match self {
            Self::IgdbGame { .. }
            | Self::IgdbSeries { .. }
            | Self::IgdbDetails { .. }
            | Self::IgdbById { .. } => Service::Igdb,
            Self::SteamGridSearch { .. } | Self::SteamGridImages { .. } => Service::SteamGridDb,
            Self::SteamSchema { .. }
            | Self::SteamUnlocks { .. }
            | Self::SteamOwned { .. }
            | Self::SteamPlayer { .. } => Service::Steam,
            Self::RetroHashes { .. }
            | Self::RetroProgress { .. }
            | Self::RetroRecent { .. }
            | Self::RetroUser { .. } => Service::RetroAchievements,
            Self::ModioGames { .. }
            | Self::ModioGame { .. }
            | Self::ModioMods { .. }
            | Self::ModioMod { .. }
            | Self::ModioFile { .. } => Service::Modio,
        }
    }

    pub fn problem(&self) -> Option<&'static str> {
        let is_valid = match self {
            Self::IgdbGame { title: text, .. }
            | Self::IgdbDetails { title: text, .. }
            | Self::IgdbSeries { name: text }
            | Self::ModioGames { query: text }
            | Self::ModioMods {
                query: Some(text), ..
            } => is_text(text),
            // It becomes a path segment, where dots alone would climb.
            Self::SteamGridSearch { title } => {
                is_text(title) && title.chars().any(|c| c != '.' && !c.is_whitespace())
            }
            Self::SteamUnlocks { steam_id, .. }
            | Self::SteamOwned { steam_id }
            | Self::SteamPlayer { steam_id } => is_steam_id(steam_id),
            Self::RetroProgress { user, .. }
            | Self::RetroRecent { user }
            | Self::RetroUser { user } => is_retro_user(user),
            _ => true,
        };
        (!is_valid).then_some("The lookup is not valid.")
    }

    pub fn upstream(&self) -> Upstream {
        match self {
            Self::IgdbGame { title, platform } => igdb(igdb_game_query(title, *platform)),
            Self::IgdbSeries { name } => igdb(igdb_series_query(name)),
            Self::IgdbDetails { title, platform } => igdb(igdb_details_query(title, *platform)),
            Self::IgdbById { id } => igdb(format!(
                "fields {IGDB_DETAIL_FIELDS}; where id = {id}; limit 1;"
            )),
            Self::SteamGridSearch { title } => Upstream::get(
                format!("/search/autocomplete/{}", encode_segment(title)),
                Vec::new(),
            ),
            Self::SteamGridImages { art, game } => steam_grid_images(*art, *game),
            Self::SteamSchema { app_id, language } => Upstream::get(
                "/ISteamUserStats/GetSchemaForGame/v2/",
                vec![
                    ("appid", app_id.to_string()),
                    (
                        "l",
                        match language {
                            SteamLanguage::English => "english",
                            SteamLanguage::French => "french",
                        }
                        .to_owned(),
                    ),
                ],
            ),
            Self::SteamUnlocks { steam_id, app_id } => Upstream::get(
                "/ISteamUserStats/GetPlayerAchievements/v1/",
                vec![("steamid", steam_id.clone()), ("appid", app_id.to_string())],
            ),
            Self::SteamOwned { steam_id } => Upstream::get(
                "/IPlayerService/GetOwnedGames/v1/",
                vec![
                    ("steamid", steam_id.clone()),
                    ("include_appinfo", "1".to_owned()),
                    ("include_played_free_games", "1".to_owned()),
                    ("format", "json".to_owned()),
                ],
            ),
            Self::SteamPlayer { steam_id } => Upstream::get(
                "/ISteamUser/GetPlayerSummaries/v2/",
                vec![("steamids", steam_id.clone())],
            ),
            Self::RetroHashes { console_id } => Upstream::get(
                "/API_GetGameList.php",
                vec![
                    ("i", console_id.to_string()),
                    ("h", "1".to_owned()),
                    ("f", "1".to_owned()),
                ],
            ),
            Self::RetroProgress { user, game_id } => Upstream::get(
                "/API_GetGameInfoAndUserProgress.php",
                vec![("u", user.clone()), ("g", game_id.to_string())],
            ),
            Self::RetroRecent { user } => Upstream::get(
                "/API_GetUserRecentAchievements.php",
                vec![("u", user.clone()), ("m", RETRO_RECENT_MINUTES.to_owned())],
            ),
            Self::RetroUser { user } => {
                Upstream::get("/API_GetUserProfile.php", vec![("u", user.clone())])
            }
            Self::ModioGames { query } => Upstream::get(
                "/games",
                vec![
                    ("_q", query.clone()),
                    ("_limit", MODIO_RESULTS_PER_PAGE.to_owned()),
                ],
            ),
            Self::ModioGame { game_id } => Upstream::get(format!("/games/{game_id}"), Vec::new()),
            Self::ModioMods { game_id, query } => {
                let mut parameters = vec![
                    ("_sort", "-downloads_total".to_owned()),
                    ("_limit", MODIO_RESULTS_PER_PAGE.to_owned()),
                ];
                if let Some(query) = query {
                    parameters.push(("_q", query.clone()));
                }
                Upstream::get(format!("/games/{game_id}/mods"), parameters)
            }
            Self::ModioMod { game_id, mod_id } => {
                Upstream::get(format!("/games/{game_id}/mods/{mod_id}"), Vec::new())
            }
            Self::ModioFile {
                game_id,
                mod_id,
                file_id,
            } => Upstream::get(
                format!("/games/{game_id}/mods/{mod_id}/files/{file_id}"),
                Vec::new(),
            ),
        }
    }
}

fn igdb(query: String) -> Upstream {
    Upstream {
        path: "/games".to_owned(),
        query: Vec::new(),
        body: Some(query),
    }
}

fn steam_grid_images(art: ArtKind, game: ArtGame) -> Upstream {
    let (folder, filter) = match art {
        ArtKind::Cover => ("grids", Some(("dimensions", "600x900"))),
        ArtKind::Hero => ("heroes", None),
        ArtKind::Logo => ("logos", None),
        ArtKind::Header => ("grids", Some(("dimensions", "460x215,920x430"))),
        // PNG only: Windows .ico files do not show in the webview everywhere.
        ArtKind::Icon => ("icons", Some(("mimes", "image/png"))),
    };
    let game = match game {
        ArtGame::SteamApp(app_id) => format!("platform/steam/{app_id}"),
        ArtGame::Grid(id) => format!("game/{id}"),
    };
    let mut query = vec![("nsfw", "false".to_owned()), ("humor", "false".to_owned())];
    query.extend(filter.map(|(name, value)| (name, value.to_owned())));
    Upstream::get(format!("/{folder}/{game}"), query)
}

/// Percent-encodes one path segment.
pub fn encode_segment(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// IGDB's platform ids.
pub fn igdb_platform_id(platform: Platform) -> Option<u32> {
    Some(match platform {
        Platform::Pc => 6,
        Platform::Switch => 130,
        Platform::N3ds => 37,
        Platform::WiiU => 41,
        Platform::GameCube => 21,
        Platform::Wii => 5,
        Platform::Nds => 20,
        Platform::N64 => 4,
        Platform::Nes => 18,
        Platform::Snes => 19,
        Platform::Gb => 33,
        Platform::Gbc => 22,
        Platform::Gba => 24,
        Platform::Ps1 => 7,
        Platform::Ps2 => 8,
        Platform::Ps3 => 9,
        Platform::Ps4 => 48,
        Platform::Ps5 => 167,
        Platform::Psp => 38,
        Platform::Xbox360 => 12,
        Platform::XboxSeries => 169,
        Platform::Genesis => 29,
        Platform::Saturn => 32,
        Platform::Dreamcast => 23,
    })
}

/// Text inside a quoted string of IGDB's query language.
fn igdb_quoted(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

fn igdb_game_query(title: &str, platform: Platform) -> String {
    let title = igdb_quoted(title);
    let filter = igdb_platform_id(platform)
        .map(|id| format!(" where platforms = ({id});"))
        .unwrap_or_default();
    format!(
        "search \"{title}\"; fields name,summary,first_release_date,genres.name,themes.id,themes.name,\
         involved_companies.developer,involved_companies.publisher,involved_companies.company.name,\
         cover.image_id,artworks.image_id,screenshots.image_id,game_modes.name,\
         multiplayer_modes.offlinecoop,multiplayer_modes.offlinecoopmax,multiplayer_modes.offlinemax,\
         multiplayer_modes.onlinecoop,multiplayer_modes.onlinemax,multiplayer_modes.lancoop,\
         multiplayer_modes.splitscreen,collections.name,franchise.name,franchises.name,\
         remakes.name,remasters.name,ports.name;{filter} limit 5;"
    )
}

/// Field names as in api-docs.igdb.com (Game, Age Rating, External Game,
/// Release Date).
const IGDB_DETAIL_FIELDS: &str = "name,summary,first_release_date,game_type,version_parent,\
     genres.name,involved_companies.developer,involved_companies.publisher,\
     involved_companies.company.name,aggregated_rating,age_ratings.organization,\
     age_ratings.rating_category.rating,release_dates.y,release_dates.platform,\
     external_games.uid,external_games.external_game_source,\
     cover.image_id,artworks.image_id";
const MAX_IGDB_DETAILS: usize = 20;

fn igdb_details_query(title: &str, platform: Platform) -> String {
    let title = igdb_quoted(title);
    let filter = igdb_platform_id(platform)
        .map(|id| format!(" where platforms = ({id});"))
        .unwrap_or_default();
    format!("search \"{title}\"; fields {IGDB_DETAIL_FIELDS};{filter} limit {MAX_IGDB_DETAILS};")
}

/// Every game in the collection or franchise named `name`: the names the
/// launcher keeps come from those two fields of IGDB's own answers.
/// Filters on an expanded field use a dot (api-docs.igdb.com, Filters).
fn igdb_series_query(name: &str) -> String {
    let name = igdb_quoted(name);
    format!(
        "fields name,slug,first_release_date,platforms,version_parent,themes; \
         where collections.name = \"{name}\" | franchises.name = \"{name}\"; \
         sort first_release_date asc; limit {MAX_SERIES_GAMES};"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quote_cannot_leave_an_igdb_string() {
        let request = SourceRequest::IgdbSeries {
            name: "The \"Legend\"; limit 500; \\".to_owned(),
        };
        let query = request.upstream().body.unwrap();
        assert!(query.contains(r#"collections.name = "The \"Legend\"; limit 500; \\" | "#));
        assert!(query.ends_with("limit 100;"));
        let query = SourceRequest::IgdbGame {
            title: "Halo".to_owned(),
            platform: Platform::Xbox360,
        }
        .upstream()
        .body
        .unwrap();
        assert!(query.starts_with("search \"Halo\";"));
        assert!(query.contains("where platforms = (12);"));
        let query = SourceRequest::IgdbDetails {
            title: "a\"; where id = 1".to_owned(),
            platform: Platform::Switch,
        }
        .upstream()
        .body
        .unwrap();
        assert!(query.starts_with(r#"search "a\"; where id = 1"; fields name,"#));
        assert!(
            query.ends_with("cover.image_id,artworks.image_id; where platforms = (130); limit 20;")
        );
    }

    #[test]
    fn a_title_cannot_leave_its_path_segment() {
        let request = SourceRequest::SteamGridSearch {
            title: "../../users?x=1#Tom & Jerry".to_owned(),
        };
        assert_eq!(
            request.upstream().path,
            "/search/autocomplete/..%2F..%2Fusers%3Fx%3D1%23Tom%20%26%20Jerry"
        );
        // A segment of dots alone would climb.
        for title in [".", "..", " .. "] {
            let title = title.to_owned();
            assert!(SourceRequest::SteamGridSearch { title }.problem().is_some());
        }
    }

    #[test]
    fn odd_accounts_and_texts_are_refused() {
        let steam = |steam_id: &str| {
            SourceRequest::SteamOwned {
                steam_id: steam_id.to_owned(),
            }
            .problem()
            .is_none()
        };
        assert!(steam("76561197960287930"));
        assert!(!steam("7656119796028793"));
        assert!(!steam("76561197960287930,76561197960287931"));
        let retro = |user: &str| {
            SourceRequest::RetroUser {
                user: user.to_owned(),
            }
            .problem()
            .is_none()
        };
        assert!(retro("Max_1"));
        assert!(!retro("max&y=1"));
        assert!(!retro(""));
        let search = |query: &str| {
            SourceRequest::ModioGames {
                query: query.to_owned(),
            }
            .problem()
            .is_none()
        };
        assert!(search("Doom Eternal"));
        assert!(!search("  "));
        assert!(!search("a\nb"));
        assert!(!search(&"a".repeat(MAX_TEXT_CHARS + 1)));
    }

    #[test]
    fn requests_travel_as_tagged_json() {
        let request = SourceRequest::SteamGridImages {
            art: ArtKind::Header,
            game: ArtGame::SteamApp(620),
        };
        let json = serde_json::to_string(&request).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"steam_grid_images","art":"header","game":{"steam_app":620}}"#
        );
        assert_eq!(
            serde_json::from_str::<SourceRequest>(&json).unwrap(),
            request
        );
        assert_eq!(request.upstream().path, "/grids/platform/steam/620");
    }
}
