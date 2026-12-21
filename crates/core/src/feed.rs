//! The activity feed and reviews between people on the same Depot. See the
//! feed section of `docs/provider-api.md`. The Depot builds every page for its
//! viewer: privacy and hidden games are applied there, not in the launcher.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::social::{PresenceGame, Visibility, is_valid_game, is_valid_text};

pub const MAX_POST_CHARACTERS: usize = 2000;
pub const MAX_COMMENT_CHARACTERS: usize = 500;
pub const MAX_REVIEW_CHARACTERS: usize = 4000;
/// Entries in one feed page.
pub const FEED_PAGE_SIZE: usize = 30;

/// Someone named in the feed, as the viewer may see them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PersonRef {
    #[ts(type = "number")]
    pub id: i64,
    pub display_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Reaction {
    Like,
    Gg,
    Wow,
    Laugh,
}

impl Reaction {
    pub const ALL: [Self; 4] = [Self::Like, Self::Gg, Self::Wow, Self::Laugh];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Like => "like",
            Self::Gg => "gg",
            Self::Wow => "wow",
            Self::Laugh => "laugh",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|reaction| reaction.as_str() == value)
    }
}

/// What happened, by kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ActivityKind {
    /// The author played a game, one entry per game and evening.
    Played {
        game: PresenceGame,
        #[ts(type = "number")]
        minutes: i64,
    },
    /// Friends played the same game at the same time. The author is empty.
    PlayedTogether {
        game: PresenceGame,
        people: Vec<PersonRef>,
        #[ts(type = "number")]
        minutes: i64,
    },
    /// A game arrived on the Depot. The author is empty.
    NewGame {
        depot_game_id: String,
        title: String,
        platform: String,
    },
    /// The owner answered the author's request.
    RequestFulfilled {
        depot_game_id: String,
        title: String,
        platform: String,
    },
    /// The author wrote a post.
    Post {
        body: String,
        game: Option<PresenceGame>,
        visibility: Visibility,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReactionCount {
    pub reaction: Reaction,
    pub count: u32,
    pub is_mine: bool,
}

/// One feed entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Activity {
    #[ts(type = "number")]
    pub id: i64,
    pub author: Option<PersonRef>,
    pub kind: ActivityKind,
    /// Unix seconds.
    #[ts(type = "number")]
    pub created_at: i64,
    /// Every reaction with at least one person, in `Reaction::ALL` order.
    pub reactions: Vec<ReactionCount>,
    pub comment_count: u32,
    /// The viewer took part: they may remove it from the feed.
    pub can_remove: bool,
}

/// Where the next page starts: `?before_time=&before_id=`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FeedCursor {
    #[ts(type = "number")]
    pub created_at: i64,
    #[ts(type = "number")]
    pub id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FeedPage {
    pub items: Vec<Activity>,
    /// Empty at the end of the feed.
    pub next_before: Option<FeedCursor>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewPost {
    pub body: String,
    pub game: Option<PresenceGame>,
    /// Community or friends: a post for the author alone is not a post.
    pub visibility: Visibility,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReactionUpdate {
    pub reaction: Reaction,
    pub is_on: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Comment {
    #[ts(type = "number")]
    pub id: i64,
    pub author: PersonRef,
    pub body: String,
    #[ts(type = "number")]
    pub created_at: i64,
    /// Its author, or the author of the entry, may delete it.
    pub can_delete: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewComment {
    pub body: String,
}

/// A thumbs up or down on a game, with optional text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Review {
    pub author: PersonRef,
    pub is_positive: bool,
    pub body: String,
    #[ts(type = "number")]
    pub updated_at: i64,
}

/// Every review of one game on the Depot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameReviews {
    pub positive: u32,
    pub negative: u32,
    /// Newest first, the viewer's own left out.
    pub reviews: Vec<Review>,
    pub mine: Option<Review>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReviewUpdate {
    pub game: PresenceGame,
    pub is_positive: bool,
    pub body: String,
}

/// Text a person writes: not blank, within its limit, lines allowed.
pub fn is_valid_writing(text: &str, max_characters: usize) -> bool {
    !text.trim().is_empty() && is_valid_text(text, max_characters, true)
}

pub fn is_valid_post(post: &NewPost) -> bool {
    is_valid_writing(&post.body, MAX_POST_CHARACTERS)
        && post.visibility != Visibility::Me
        && post.game.as_ref().is_none_or(is_valid_game)
}

pub fn is_valid_review(review: &ReviewUpdate) -> bool {
    is_valid_game(&review.game)
        && (review.body.trim().is_empty() || is_valid_writing(&review.body, MAX_REVIEW_CHARACTERS))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> PresenceGame {
        PresenceGame {
            game_key: "pc:celeste".to_owned(),
            title: "Celeste".to_owned(),
            platform: "pc".to_owned(),
        }
    }

    #[test]
    fn posts_need_text_and_an_audience() {
        let post = NewPost {
            body: "First run done\nwhat a game".to_owned(),
            game: Some(game()),
            visibility: Visibility::Friends,
        };
        assert!(is_valid_post(&post));
        assert!(!is_valid_post(&NewPost {
            body: "   ".to_owned(),
            ..post.clone()
        }));
        assert!(!is_valid_post(&NewPost {
            visibility: Visibility::Me,
            ..post.clone()
        }));
        assert!(!is_valid_post(&NewPost {
            body: "x".repeat(MAX_POST_CHARACTERS + 1),
            ..post
        }));
    }

    #[test]
    fn reviews_may_be_a_thumb_alone() {
        let review = ReviewUpdate {
            game: game(),
            is_positive: true,
            body: String::new(),
        };
        assert!(is_valid_review(&review));
        assert!(!is_valid_review(&ReviewUpdate {
            body: "bad\u{7}".to_owned(),
            ..review.clone()
        }));
        assert!(!is_valid_review(&ReviewUpdate {
            game: PresenceGame {
                game_key: "nope".to_owned(),
                ..game()
            },
            ..review
        }));
    }

    #[test]
    fn reactions_round_trip() {
        for reaction in Reaction::ALL {
            assert_eq!(Reaction::parse(reaction.as_str()), Some(reaction));
        }
        assert_eq!(Reaction::parse("heart"), None);
    }
}
