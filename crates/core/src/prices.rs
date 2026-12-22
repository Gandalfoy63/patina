//! Price history from IsThereAnyDeal, looked up through the Depot (section
//! 8.16). The Depot holds the API key and makes every request; launchers
//! get prices only.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const MAX_TITLE_CHARS: usize = 200;
/// How far back the history goes.
pub const HISTORY_DAYS: i64 = 2 * 365;
/// The most price changes kept per answer, newest first.
pub const MAX_POINTS: usize = 500;
pub const DEFAULT_COUNTRY: &str = "US";

/// `GET /api/v1/prices` query: a Steam app id, else an exact title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PriceQuery {
    #[serde(default)]
    pub steam_app_id: Option<u32>,
    #[serde(default)]
    pub title: Option<String>,
    /// ISO 3166-1 alpha-2, uppercase.
    pub country: String,
}

pub fn is_valid_country(country: &str) -> bool {
    country.len() == 2
        && country
            .chars()
            .all(|character| character.is_ascii_uppercase())
}

impl PriceQuery {
    pub fn problem(&self) -> Option<&'static str> {
        if !is_valid_country(&self.country) {
            return Some("The country is not a two-letter code.");
        }
        if self.steam_app_id == Some(0) {
            return Some("The Steam app id is not valid.");
        }
        match self.title.as_deref().map(str::trim) {
            Some(title)
                if title.is_empty()
                    || title.chars().count() > MAX_TITLE_CHARS
                    || title.chars().any(char::is_control) =>
            {
                Some("The title is not valid.")
            }
            None if self.steam_app_id.is_none() => Some("Give a Steam app id or a title."),
            _ => None,
        }
    }

    /// The cache key: one answer per game and country.
    pub fn cache_key(&self) -> String {
        match (self.steam_app_id, self.title.as_deref()) {
            (Some(app_id), _) => format!("app:{app_id}:{}", self.country),
            (None, title) => format!(
                "title:{}:{}",
                title.unwrap_or_default().trim().to_lowercase(),
                self.country
            ),
        }
    }
}

/// One price at one shop from `timestamp` on. Amounts are in the currency's
/// smallest unit (cents).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PricePoint {
    #[ts(type = "number")]
    pub timestamp: i64,
    pub shop_id: u32,
    pub shop_name: String,
    pub price_cents: u32,
    pub regular_cents: u32,
    pub currency: String,
    /// Percent off the regular price.
    pub cut: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "status", rename_all = "snake_case")]
#[ts(export)]
pub enum PriceHistory {
    /// The Depot has no IsThereAnyDeal key.
    NotConfigured,
    NotFound,
    /// IsThereAnyDeal refused or could not be reached; try later.
    Unavailable,
    Found {
        title: String,
        /// The game's page on IsThereAnyDeal, which its terms ask to link.
        page_url: String,
        /// Newest first.
        history: Vec<PricePoint>,
        /// The lowest price ever seen in this country.
        lowest: Option<PricePoint>,
        #[ts(type = "number")]
        fetched_at: i64,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(app: Option<u32>, title: Option<&str>, country: &str) -> PriceQuery {
        PriceQuery {
            steam_app_id: app,
            title: title.map(str::to_owned),
            country: country.to_owned(),
        }
    }

    #[test]
    fn checks_the_query() {
        assert_eq!(query(Some(620), None, "FR").problem(), None);
        assert_eq!(query(None, Some("Portal 2"), "US").problem(), None);
        assert!(query(None, None, "US").problem().is_some());
        assert!(query(Some(620), None, "fr").problem().is_some());
        assert!(query(Some(620), None, "FRA").problem().is_some());
        assert!(query(Some(0), None, "US").problem().is_some());
        assert!(query(None, Some("  "), "US").problem().is_some());
        assert!(query(None, Some("a\nb"), "US").problem().is_some());
    }

    #[test]
    fn caches_per_game_and_country() {
        assert_eq!(query(Some(620), Some("x"), "FR").cache_key(), "app:620:FR");
        assert_eq!(
            query(None, Some(" Portal 2 "), "US").cache_key(),
            "title:portal 2:US"
        );
    }
}
