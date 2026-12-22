//! Soundtracks (section 8.16): which files are a game's music, for the
//! launcher's player on this PC and for a Depot game's soundtrack folder.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const AUDIO_EXTENSIONS: &[&str] = &["mp3", "flac", "ogg", "opus", "m4a", "wav"];
/// Folder names, lowercase, that hold a soundtrack inside a game.
const SOUNDTRACK_FOLDERS: &[&str] = &["soundtrack", "ost", "original soundtrack", "music"];
pub const MAX_TRACKS: usize = 500;

/// The audio type of a track, from its extension, for the player.
pub fn content_type(extension: &str) -> Option<&'static str> {
    Some(match extension.to_ascii_lowercase().as_str() {
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "ogg" => "audio/ogg",
        "opus" => "audio/ogg",
        "m4a" => "audio/mp4",
        "wav" => "audio/wav",
        _ => return None,
    })
}

pub fn is_audio_extension(extension: &str) -> bool {
    AUDIO_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
}

pub fn is_soundtrack_name(name: &str) -> bool {
    let name = name.to_lowercase();
    SOUNDTRACK_FOLDERS.contains(&name.as_str())
        || name.ends_with(" soundtrack")
        || name.ends_with(" ost")
}

/// A track's name from its file stem: `03 - Resurrections` is `Resurrections`.
pub fn track_title(stem: &str) -> String {
    let trimmed = stem
        .trim_start_matches(|character: char| character.is_ascii_digit())
        .trim_start_matches([' ', '-', '.', '_']);
    if trimmed.is_empty() {
        stem.to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Of a game's relative paths (`/` between folders), the audio files of its
/// first soundtrack folder, sorted so track numbers keep their order.
pub fn soundtrack_paths<'a>(paths: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut tracks: Vec<(&str, &str)> = paths
        .into_iter()
        .filter_map(|path| {
            let (folder, file) = path.rsplit_once('/')?;
            let (_, extension) = file.rsplit_once('.')?;
            let is_in_soundtrack = folder.split('/').any(is_soundtrack_name);
            (is_audio_extension(extension) && is_in_soundtrack).then_some((folder, path))
        })
        .collect();
    tracks.sort_unstable();
    let Some(first_folder) = tracks.first().map(|(folder, _)| *folder) else {
        return Vec::new();
    };
    tracks
        .into_iter()
        .filter(|(folder, _)| *folder == first_folder)
        .map(|(_, path)| path)
        .take(MAX_TRACKS)
        .collect()
}

/// One track of a Depot game's soundtrack, streamed with
/// `GET /api/v1/games/{id}/file`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotTrack {
    pub path: String,
    pub title: String,
    #[ts(type = "number")]
    pub size_bytes: i64,
}

/// `GET /api/v1/games/{id}/soundtrack`: the tracks of the build named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepotSoundtrack {
    pub build_id: String,
    pub tracks: Vec<DepotTrack>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_lose_their_track_numbers() {
        assert_eq!(track_title("03 - Resurrections"), "Resurrections");
        assert_eq!(track_title("12.First Steps"), "First Steps");
        assert_eq!(track_title("1999"), "1999");
    }

    #[test]
    fn only_the_first_soundtrack_folder_counts() {
        let paths = [
            "Game.exe",
            "Data/music.pak",
            "Soundtrack/02 - b.FLAC",
            "Soundtrack/01 - a.flac",
            "Soundtrack/cover.jpg",
            "Extras/Game OST/01.mp3",
            "Data/Music/theme.ogg",
            "music.mp3",
        ];
        assert_eq!(
            soundtrack_paths(paths),
            ["Data/Music/theme.ogg"],
            "Data/Music sorts first"
        );
        let paths = [
            "Soundtrack/02 - b.FLAC",
            "Soundtrack/01 - a.flac",
            "Soundtrack/cover.jpg",
        ];
        assert_eq!(
            soundtrack_paths(paths),
            ["Soundtrack/01 - a.flac", "Soundtrack/02 - b.FLAC"]
        );
    }
}
