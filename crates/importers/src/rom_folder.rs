//! Folders of ROMs and disc images, in any layout: a flat "PS2" folder, a
//! RetroArch-style tree, or loose files dropped into a Patina library folder.
//!
//! Game folders that already have a `.patina` manifest are left to
//! [`crate::library_folder`].

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use patina_core::game::{GameMetadata, Store};
use patina_core::manifest::MANIFEST_DIR;
use patina_core::platform::Platform;

use crate::rom_detect::{detect, platform_from_folders};
use crate::{Artwork, ImportError, ImportedGame, LaunchTarget, LibrarySource};

/// Deep enough for `<library>/<platform>/<format>/<game>/<disc>`.
const MAX_DEPTH: usize = 6;
/// Formats that list other files: those files are parts, not games.
const PLAYLIST_FORMATS: &[&str] = &["cue", "gdi", "m3u"];

#[derive(Debug, Clone)]
pub struct RomFolderSource {
    root: PathBuf,
}

impl RomFolderSource {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

/// One file that is a game, before grouping.
#[derive(Debug, Clone)]
struct Candidate {
    path: PathBuf,
    extension: String,
    platform: Platform,
    serial: Option<String>,
    size: u64,
}

impl LibrarySource for RomFolderSource {
    fn store(&self) -> Store {
        Store::Manual
    }

    fn scan(&self) -> Result<Vec<ImportedGame>, ImportError> {
        if !self.root.is_dir() {
            return Err(ImportError::Io {
                path: self.root.clone(),
                source: std::io::Error::from(std::io::ErrorKind::NotFound),
            });
        }
        Ok(self.games_among(&list_files(&self.root)))
    }
}

/// The source id of a ROM: its path inside the library folder. A ROM that
/// moves gets a new one, so whoever moves it must update the source too.
pub fn rom_external_id(root: &Path, path: &Path) -> String {
    let relative = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    format!("rom:{relative}")
}

/// Every file that belongs to the game whose main file is `main`, all in its
/// folder: listed tracks and discs, the other discs of a set, Switch updates
/// and DLC, and files with the same name such as saves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameFiles {
    pub files: Vec<PathBuf>,
    /// A playlist points outside the game's folder: moving it would break it.
    pub has_outside_references: bool,
}

pub fn game_files(main: &Path) -> GameFiles {
    let Some(folder) = main.parent() else {
        return GameFiles::default();
    };
    let siblings: Vec<PathBuf> = std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.is_file())
                .collect()
        })
        .unwrap_or_default();
    let stem = |path: &Path| {
        path.file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default()
    };

    let mut files: BTreeSet<PathBuf> = BTreeSet::from([main.to_path_buf()]);
    if let Some(base) = strip_disc_number(&stem(main)) {
        files.extend(
            siblings
                .iter()
                .filter(|path| strip_disc_number(&stem(path)).as_deref() == Some(base.as_str()))
                .cloned(),
        );
    }
    if let Some(title_id) = switch_title_id(main) {
        let base = switch_base_id(&title_id).unwrap_or(title_id);
        files.extend(
            siblings
                .iter()
                .filter(|path| {
                    switch_title_id(path)
                        .is_some_and(|id| switch_base_id(&id).unwrap_or(id) == base)
                })
                .cloned(),
        );
    }

    let mut has_outside_references = false;
    // Two rounds: an m3u lists cue files, which list tracks.
    for _ in 0..2 {
        let stems: HashSet<String> = files.iter().map(|path| stem(path)).collect();
        files.extend(
            siblings
                .iter()
                .filter(|path| stems.contains(&stem(path)))
                .cloned(),
        );
        let playlists: Vec<PathBuf> = files
            .iter()
            .filter(|path| {
                extension_of(path)
                    .is_some_and(|extension| PLAYLIST_FORMATS.contains(&extension.as_str()))
            })
            .cloned()
            .collect();
        for playlist in playlists {
            let extension = extension_of(&playlist).unwrap_or_default();
            let Ok(text) = std::fs::read_to_string(&playlist) else {
                continue;
            };
            for name in playlist_entries(&extension, &text) {
                let part = folder.join(&name);
                let stays_inside = Path::new(&name)
                    .components()
                    .all(|component| matches!(component, std::path::Component::Normal(_)));
                if !stays_inside {
                    has_outside_references = true;
                } else if part.is_file() {
                    files.insert(part);
                }
            }
        }
    }
    GameFiles {
        files: files.into_iter().collect(),
        has_outside_references,
    }
}

impl RomFolderSource {
    /// The games these files make: tracks and discs are parts of theirs, and
    /// a file whose platform is unclear is left out. Reads headers.
    pub fn games_among(&self, files: &[PathBuf]) -> Vec<ImportedGame> {
        let parts = referenced_parts(files);
        let mut candidates: Vec<Candidate> = files
            .iter()
            .filter(|path| !parts.contains(*path))
            .filter_map(|path| classify(path))
            .collect();
        candidates.sort_by(|left, right| left.path.cmp(&right.path));
        group(candidates)
            .into_iter()
            .map(|candidate| self.to_game(candidate))
            .collect()
    }

    fn to_game(&self, candidate: Candidate) -> ImportedGame {
        let file_name = candidate
            .path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        ImportedGame {
            store: Store::Manual,
            external_id: rom_external_id(&self.root, &candidate.path),
            title: clean_title(&file_name),
            platform: candidate.platform,
            is_installed: true,
            install_path: candidate.path.parent().map(Path::to_path_buf),
            size_bytes: Some(candidate.size),
            playtime_minutes: 0,
            last_played: None,
            launch: Some(LaunchTarget::Rom {
                path: candidate.path.clone(),
            }),
            artwork: Artwork::default(),
            metadata: GameMetadata::default(),
            version: None,
            file_format: Some(candidate.extension),
            serial: candidate.serial,
        }
    }
}

fn list_files(root: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(root)
        .max_depth(MAX_DEPTH)
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            let is_hidden = name.starts_with('.') && entry.depth() > 0;
            let has_manifest =
                entry.file_type().is_dir() && entry.path().join(MANIFEST_DIR).is_dir();
            !is_hidden && !has_manifest
        })
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .collect()
}

fn extension_of(path: &Path) -> Option<String> {
    Some(path.extension()?.to_string_lossy().to_ascii_lowercase())
}

/// Files listed by `.cue`, `.gdi` and `.m3u` files: tracks and discs.
pub fn referenced_parts(files: &[PathBuf]) -> HashSet<PathBuf> {
    let mut parts = HashSet::new();
    for file in files {
        let Some(extension) = extension_of(file) else {
            continue;
        };
        if !PLAYLIST_FORMATS.contains(&extension.as_str()) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        let Some(folder) = file.parent() else {
            continue;
        };
        for name in playlist_entries(&extension, &text) {
            parts.insert(folder.join(name));
        }
    }
    parts
}

fn playlist_entries(extension: &str, text: &str) -> Vec<String> {
    match extension {
        // FILE "Game (Track 1).bin" BINARY
        "cue" => text
            .lines()
            .filter_map(|line| {
                let rest = line.trim().strip_prefix("FILE ")?;
                let rest = rest.trim();
                let name = match rest.strip_prefix('"') {
                    Some(quoted) => quoted.split('"').next()?,
                    None => rest.split_whitespace().next()?,
                };
                Some(name.to_owned())
            })
            .collect(),
        // 1 0 4 2352 "track01.bin" 0  or  1 0 4 2352 track01.bin 0
        "gdi" => text
            .lines()
            .skip(1)
            .filter_map(|line| {
                let line = line.trim();
                if let Some(start) = line.find('"') {
                    return line[start + 1..].split('"').next().map(str::to_owned);
                }
                line.split_whitespace().nth(4).map(str::to_owned)
            })
            .collect(),
        "m3u" => text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

fn classify(path: &Path) -> Option<Candidate> {
    let extension = extension_of(path)?;
    let candidates = Platform::candidates_for_extension(&extension);
    if candidates.is_empty() || extension == "exe" {
        return None;
    }
    let size = path.metadata().ok()?.len();
    let probe_path = if extension == "cue" {
        first_track(path)?
    } else {
        path.to_path_buf()
    };
    let probe_extension = extension_of(&probe_path).unwrap_or_default();

    let detection = if candidates.len() > 1 {
        detect(&probe_path, &probe_extension)
    } else {
        Default::default()
    };
    let platform = match detection.platform {
        Some(platform) if candidates.contains(&platform) => Some(platform),
        _ if candidates.len() == 1 => candidates.first().copied(),
        _ => platform_from_folders(path, &candidates),
    };
    let Some(platform) = platform else {
        tracing::debug!(path = %path.display(), "skipped a file whose platform is unclear");
        return None;
    };
    let serial = detection.serial.or_else(|| switch_title_id(path));
    Some(Candidate {
        path: path.to_path_buf(),
        extension,
        platform,
        serial,
        size,
    })
}

fn first_track(cue: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(cue).ok()?;
    let name = playlist_entries("cue", &text).into_iter().next()?;
    Some(cue.parent()?.join(name))
}

/// `Game [0100ABCD12340000][v0].nsp` carries its title id in brackets.
pub fn switch_title_id(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_string_lossy();
    name.split(['[', ']'])
        .find(|part| is_switch_title_id(part))
        .map(str::to_ascii_uppercase)
}

pub(crate) fn is_switch_title_id(text: &str) -> bool {
    text.len() == 16 && text.starts_with("01") && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The base game a Switch update (`...800`) or DLC belongs to.
pub fn switch_base_id(title_id: &str) -> Option<String> {
    let value = u64::from_str_radix(title_id, 16).ok()?;
    if value & 0xFFF == 0 {
        return Some(format!("{value:016X}"));
    }
    if value & 0xFFF == 0x800 {
        return Some(format!("{:016X}", value & !0xFFF));
    }
    // DLC: base + 0x1000 + index.
    Some(format!("{:016X}", (value & !0xFFF).checked_sub(0x1000)?))
}

/// Merges what is one game on disk: Switch updates and DLC go with their base
/// game, and the discs of a multi-disc game with disc one.
fn group(candidates: Vec<Candidate>) -> Vec<Candidate> {
    let mut games: Vec<Candidate> = Vec::new();
    let mut seen_bases: HashSet<String> = HashSet::new();
    let mut discs: BTreeMap<(Platform, PathBuf, String), Candidate> = BTreeMap::new();

    for candidate in candidates {
        if candidate.platform == Platform::Switch {
            if let Some(title_id) = &candidate.serial {
                let base = switch_base_id(title_id).unwrap_or_else(|| title_id.clone());
                if &base != title_id || !seen_bases.insert(base) {
                    continue;
                }
            }
            games.push(candidate);
            continue;
        }
        let stem = candidate
            .path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let Some(base_title) = strip_disc_number(&stem) {
            let folder = candidate
                .path
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default();
            discs
                .entry((candidate.platform, folder, base_title))
                .or_insert(candidate);
            continue;
        }
        games.push(candidate);
    }
    // Candidates are sorted by path, so the first disc kept is disc one.
    games.extend(discs.into_values());
    games.sort_by(|left, right| left.path.cmp(&right.path));
    games
}

/// `Game (Disc 2) (USA)` gives `Game (USA)`; names without a disc number give `None`.
pub fn strip_disc_number(stem: &str) -> Option<String> {
    let lower = stem.to_ascii_lowercase();
    let start = lower.find("(disc ").or_else(|| lower.find("(cd "))?;
    let end = start + lower[start..].find(')')? + 1;
    Some(
        format!("{}{}", &stem[..start], &stem[end..])
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// `Final_Fantasy_X_(USA)_[!]` gives `Final Fantasy X`; `Legend of Zelda, The` gives
/// `The Legend of Zelda`.
pub fn clean_title(file_stem: &str) -> String {
    let mut out = String::new();
    let mut depth = 0_i32;
    for character in file_stem.chars() {
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = (depth - 1).max(0),
            '_' if depth == 0 => out.push(' '),
            _ if depth == 0 => out.push(character),
            _ => {}
        }
    }
    let title = out.split_whitespace().collect::<Vec<_>>().join(" ");
    for article in ["The", "A", "An"] {
        if let Some(rest) = title.strip_suffix(&format!(", {article}")) {
            return format!("{article} {rest}");
        }
        // "Legend of Zelda, The - A Link to the Past"
        if let Some((head, tail)) = title.split_once(&format!(", {article} - ")) {
            return format!("{article} {head} - {tail}");
        }
    }
    if title.is_empty() {
        file_stem.to_owned()
    } else {
        title
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rom_detect::tests::iso_with_file;

    fn write(root: &Path, relative: &str, bytes: &[u8]) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    fn scan(root: &Path) -> Vec<ImportedGame> {
        RomFolderSource::new(root).scan().unwrap()
    }

    #[test]
    fn finds_switch_and_ps2_games_and_groups_add_ons() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "Switch/Game One [0100ABCD12340000][v0].nsp", b"base");
        write(
            root,
            "Switch/Game One [0100ABCD12340800][v65536].nsp",
            b"update",
        );
        write(
            root,
            "Switch/Game One DLC [0100ABCD12341001][v0].nsp",
            b"dlc",
        );
        write(root, "Switch/Other.xci", b"xci");
        let ps2 = iso_with_file(
            "PLAYSTATION",
            "SYSTEM.CNF",
            b"BOOT2 = cdrom0:\\SLUS_203.12;1\n",
            false,
        );
        write(root, "loose/Some Game (USA).iso", &ps2);
        write(root, "notes.txt", b"ignored");

        let games = scan(root);
        let titles: Vec<_> = games
            .iter()
            .map(|game| (game.title.as_str(), game.platform))
            .collect();
        assert_eq!(
            titles,
            [
                ("Game One", Platform::Switch),
                ("Other", Platform::Switch),
                ("Some Game", Platform::Ps2)
            ]
        );
        assert_eq!(games[2].serial.as_deref(), Some("SLUS-20312"));
        assert_eq!(games[2].file_format.as_deref(), Some("iso"));
        assert_eq!(games[0].serial.as_deref(), Some("0100ABCD12340000"));
        assert!(
            matches!(&games[0].launch, Some(LaunchTarget::Rom { path }) if path.ends_with("Game One [0100ABCD12340000][v0].nsp"))
        );
    }

    #[test]
    fn uses_folders_for_compressed_images_and_skips_unclear_ones() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "PS2/Game.chd", b"MComprHD");
        write(dir.path(), "unsorted/Mystery.chd", b"MComprHD");
        let games = scan(dir.path());
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].platform, Platform::Ps2);
    }

    #[test]
    fn a_cue_sheet_is_one_game_with_its_tracks() {
        let dir = tempfile::tempdir().unwrap();
        let ps1 = iso_with_file(
            "PLAYSTATION",
            "SYSTEM.CNF",
            b"BOOT = cdrom:\\SCUS_944.55;1\n",
            true,
        );
        write(dir.path(), "Game (USA) (Track 1).bin", &ps1);
        write(dir.path(), "Game (USA) (Track 2).bin", b"audio");
        write(
            dir.path(),
            "Game (USA).cue",
            b"FILE \"Game (USA) (Track 1).bin\" BINARY\n  TRACK 01 MODE2/2352\nFILE \"Game (USA) (Track 2).bin\" BINARY\n  TRACK 02 AUDIO\n",
        );
        let games = scan(dir.path());
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].platform, Platform::Ps1);
        assert_eq!(games[0].file_format.as_deref(), Some("cue"));
        assert_eq!(games[0].serial.as_deref(), Some("SCUS-94455"));
    }

    #[test]
    fn multi_disc_games_launch_disc_one() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "ps2/Long Game (Disc 2) (USA).chd", b"2");
        write(dir.path(), "ps2/Long Game (Disc 1) (USA).chd", b"1");
        let games = scan(dir.path());
        assert_eq!(games.len(), 1);
        assert!(games[0].external_id.ends_with("(Disc 1) (USA).chd"));
        assert_eq!(games[0].title, "Long Game");
    }

    #[test]
    fn skips_games_that_have_a_patina_manifest() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "switch/nsp/Game/.patina/game.json", b"{}");
        write(dir.path(), "switch/nsp/Game/game.nsp", b"x");
        assert!(scan(dir.path()).is_empty());
    }

    #[test]
    fn cleans_titles() {
        assert_eq!(clean_title("Final_Fantasy_X_(USA)_[!]"), "Final Fantasy X");
        assert_eq!(
            clean_title("Legend of Zelda, The - A Link to the Past (USA)"),
            "The Legend of Zelda - A Link to the Past"
        );
        assert_eq!(clean_title("Getaway, The (Europe)"), "The Getaway");
        assert_eq!(clean_title("[0100]"), "[0100]");
    }

    #[test]
    fn works_out_switch_base_ids() {
        assert_eq!(
            switch_base_id("0100ABCD12340800").as_deref(),
            Some("0100ABCD12340000")
        );
        assert_eq!(
            switch_base_id("0100ABCD12341003").as_deref(),
            Some("0100ABCD12340000")
        );
        assert_eq!(
            switch_base_id("0100ABCD12340000").as_deref(),
            Some("0100ABCD12340000")
        );
    }

    fn names(files: &GameFiles) -> Vec<String> {
        files
            .files
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_cue_game_takes_its_tracks_and_save() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        write(
            root,
            "Game.cue",
            b"FILE \"Game (Track 1).bin\" BINARY\nFILE \"Game (Track 2).bin\" BINARY\n",
        );
        write(root, "Game (Track 1).bin", b"1");
        write(root, "Game (Track 2).bin", b"2");
        write(root, "Game.srm", b"save");
        write(root, "Other.iso", b"other");
        let files = game_files(&root.join("Game.cue"));
        assert_eq!(
            names(&files),
            [
                "Game (Track 1).bin",
                "Game (Track 2).bin",
                "Game.cue",
                "Game.srm"
            ]
        );
        assert!(!files.has_outside_references);
    }

    #[test]
    fn a_disc_set_moves_together() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        write(root, "Saga (Disc 1) (USA).chd", b"1");
        write(root, "Saga (Disc 2) (USA).chd", b"2");
        write(root, "Saga (Disc 1) (Europe).chd", b"e");
        let files = game_files(&root.join("Saga (Disc 1) (USA).chd"));
        assert_eq!(
            names(&files),
            ["Saga (Disc 1) (USA).chd", "Saga (Disc 2) (USA).chd"]
        );
    }

    #[test]
    fn switch_updates_and_dlc_follow_the_base_game() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        write(root, "Game [0100ABCD12340000][v0].nsp", b"base");
        write(root, "Game [0100ABCD12340800][v65536].nsp", b"update");
        write(root, "Game DLC [0100ABCD12341001][v0].nsp", b"dlc");
        write(root, "Other [0100FFFF00000000][v0].nsp", b"other");
        let files = game_files(&root.join("Game [0100ABCD12340000][v0].nsp"));
        assert_eq!(files.files.len(), 3);
        assert!(!names(&files).iter().any(|name| name.starts_with("Other")));
    }

    #[test]
    fn a_playlist_pointing_outside_its_folder_is_flagged() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        write(root, "games/Game.m3u", b"../discs/Game (Disc 1).cue\n");
        let files = game_files(&root.join("games/Game.m3u"));
        assert!(files.has_outside_references);
    }

    #[test]
    fn external_ids_use_forward_slashes_inside_the_root() {
        let root = Path::new("/library");
        assert_eq!(
            rom_external_id(root, Path::new("/library/ps2/iso/Game/Game.iso")),
            "rom:ps2/iso/Game/Game.iso"
        );
    }
}
