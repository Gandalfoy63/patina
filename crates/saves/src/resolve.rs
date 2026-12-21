//! Turning manifest rules into save files on this computer.
//!
//! A rule starts with a placeholder (`<base>`, `<winAppData>`, `<xdgData>`)
//! naming a folder; the rest is a glob. Each file found keeps a portable
//! path, `<placeholder>/relative/path`, so a snapshot made on one computer
//! restores into the matching folder on another, Windows or a Wine prefix.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use crate::SaveError;
use crate::manifest::{FileRule, ManifestGame, Os};

/// Ceilings for one game, far above any real save folder.
const MAX_FILES: usize = 20_000;
const MAX_TOTAL_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Windows' per-user and system folders: the real ones, or those inside a
/// Wine or Proton prefix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsFolders {
    pub profile: PathBuf,
    pub app_data: PathBuf,
    pub local_app_data: PathBuf,
    pub local_app_data_low: PathBuf,
    pub documents: PathBuf,
    pub public: PathBuf,
    pub program_data: PathBuf,
    pub windows: PathBuf,
}

impl WindowsFolders {
    /// The folders of `user` inside a prefix's `drive_c`.
    pub fn in_prefix(drive_c: &Path, user: &str) -> Self {
        let profile = drive_c.join("users").join(user);
        let documents = ["Documents", "My Documents"]
            .iter()
            .map(|name| profile.join(name))
            .find(|path| path.is_dir())
            .unwrap_or_else(|| profile.join("Documents"));
        Self {
            app_data: profile.join("AppData/Roaming"),
            local_app_data: profile.join("AppData/Local"),
            local_app_data_low: profile.join("AppData/LocalLow"),
            documents,
            public: drive_c.join("users/Public"),
            program_data: drive_c.join("ProgramData"),
            windows: drive_c.join("windows"),
            profile,
        }
    }

    /// This Windows installation's folders, from the environment.
    #[cfg(windows)]
    pub fn this_system() -> Option<Self> {
        let variable = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let profile = variable("USERPROFILE")?;
        let local_app_data = variable("LOCALAPPDATA")?;
        Some(Self {
            app_data: variable("APPDATA")?,
            local_app_data_low: local_app_data
                .parent()
                .map(|parent| parent.join("LocalLow"))
                .unwrap_or_else(|| profile.join(r"AppData\LocalLow")),
            local_app_data,
            documents: profile.join("Documents"),
            public: variable("PUBLIC").unwrap_or_else(|| PathBuf::from(r"C:\Users\Public")),
            program_data: variable("ProgramData")
                .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData")),
            windows: variable("WINDIR").unwrap_or_else(|| PathBuf::from(r"C:\Windows")),
            profile,
        })
    }
}

/// Where and how a game runs, which decides the rules that apply and the
/// folders their placeholders stand for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveContext {
    /// `Windows` for a Windows game, natively or in a prefix.
    pub os: Os,
    /// The manifest's store name: `steam`, `gog`, `epic`, `uplay`, `microsoft`.
    pub store: Option<String>,
    pub install_dir: Option<PathBuf>,
    /// The user's real home folder, for Linux rules.
    pub home: PathBuf,
    pub xdg_data: Option<PathBuf>,
    pub xdg_config: Option<PathBuf>,
    /// The data folder of the emulator a console game runs in.
    pub emulator_data: Option<PathBuf>,
    pub windows: Option<WindowsFolders>,
    pub user_name: String,
}

/// A save file on disk, with the path a snapshot records for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFile {
    pub path: PathBuf,
    pub portable: String,
    pub size_bytes: u64,
    /// Unix seconds.
    pub modified: i64,
}

const PLACEHOLDERS: &[&str] = &[
    "<base>",
    "<root>",
    "<home>",
    "<winAppData>",
    "<winLocalAppData>",
    "<winLocalAppDataLow>",
    "<winDocuments>",
    "<winPublic>",
    "<winProgramData>",
    "<winDir>",
    "<xdgData>",
    "<xdgConfig>",
    "<emulatorData>",
];

impl SaveContext {
    /// The folder a leading placeholder stands for here.
    pub fn folder(&self, placeholder: &str) -> Option<PathBuf> {
        let windows = self.windows.as_ref();
        match placeholder {
            "<base>" => self.install_dir.clone(),
            "<root>" => self.install_dir.as_ref()?.parent().map(Path::to_path_buf),
            "<home>" => match (self.os, windows) {
                (Os::Windows, Some(windows)) => Some(windows.profile.clone()),
                _ => Some(self.home.clone()),
            },
            "<winAppData>" => windows.map(|folders| folders.app_data.clone()),
            "<winLocalAppData>" => windows.map(|folders| folders.local_app_data.clone()),
            "<winLocalAppDataLow>" => windows.map(|folders| folders.local_app_data_low.clone()),
            "<winDocuments>" => windows.map(|folders| folders.documents.clone()),
            "<winPublic>" => windows.map(|folders| folders.public.clone()),
            "<winProgramData>" => windows.map(|folders| folders.program_data.clone()),
            "<winDir>" => windows.map(|folders| folders.windows.clone()),
            "<xdgData>" => self.xdg_data.clone(),
            "<xdgConfig>" => self.xdg_config.clone(),
            "<emulatorData>" => self.emulator_data.clone(),
            _ => None,
        }
    }

    fn applies(&self, rule: &FileRule) -> bool {
        // Settings are left alone: they often hold this computer's display
        // and controls.
        let is_wanted = rule.is_save || !rule.is_config;
        let is_now = rule.when.is_empty()
            || rule.when.iter().any(|condition| {
                condition.os.is_none_or(|os| os == self.os)
                    && condition
                        .store
                        .as_deref()
                        .is_none_or(|store| Some(store) == self.store.as_deref())
            });
        is_wanted && is_now
    }

    /// The game's save files here, each once.
    pub fn find_files(&self, game: &ManifestGame) -> Result<Vec<SaveFile>, SaveError> {
        let mut seen = HashSet::new();
        let mut files = Vec::new();
        let mut total_bytes = 0_u64;
        for rule in game.files.iter().filter(|rule| self.applies(rule)) {
            let Some((placeholder, root, pattern)) = self.rule_pattern(&rule.path) else {
                continue;
            };
            let options = glob::MatchOptions {
                case_sensitive: self.os != Os::Windows,
                require_literal_separator: true,
                require_literal_leading_dot: false,
            };
            let Ok(paths) = glob::glob_with(&pattern, options) else {
                tracing::debug!(rule = %rule.path, "skipping a save rule that is not a valid pattern");
                continue;
            };
            for found in paths.flatten() {
                for path in files_under(&found) {
                    if !seen.insert(path.clone()) {
                        continue;
                    }
                    let Some(file) = save_file(&path, placeholder, &root) else {
                        continue;
                    };
                    total_bytes += file.size_bytes;
                    files.push(file);
                    if files.len() > MAX_FILES || total_bytes > MAX_TOTAL_BYTES {
                        return Err(SaveError::TooLarge);
                    }
                }
            }
        }
        files.sort_by(|left, right| left.portable.cmp(&right.portable));
        Ok(files)
    }

    /// The leading placeholder, its folder, and the full glob pattern.
    fn rule_pattern(&self, rule: &str) -> Option<(&'static str, PathBuf, String)> {
        let placeholder = PLACEHOLDERS
            .iter()
            .find(|placeholder| rule.starts_with(*placeholder))?;
        let root = self.folder(placeholder)?;
        let rest = rule[placeholder.len()..].trim_start_matches(['/', '\\']);
        if rest.split(['/', '\\']).any(|part| part == "..") || rest.contains("<reg") {
            return None;
        }
        let game_folder = self
            .install_dir
            .as_ref()
            .and_then(|folder| folder.file_name())
            .map(|name| glob::Pattern::escape(&name.to_string_lossy()))
            .unwrap_or_default();
        let rest = rest
            .replace("<storeUserId>", "*")
            .replace("<osUserName>", &glob::Pattern::escape(&self.user_name))
            .replace("<game>", &game_folder);
        if rest.contains('<')
            && rest.contains('>')
            && PLACEHOLDERS.iter().any(|known| rest.contains(known))
        {
            return None;
        }
        let root_pattern = glob::Pattern::escape(&root.to_string_lossy().replace('\\', "/"));
        let pattern = if rest.is_empty() {
            root_pattern
        } else {
            format!("{}/{rest}", root_pattern.trim_end_matches('/'))
        };
        Some((placeholder, root, pattern))
    }

    /// Where a portable path from a snapshot goes here, or `None` when its
    /// folder has no counterpart or the path would leave it.
    pub fn target_of(&self, portable: &str) -> Option<PathBuf> {
        let placeholder = PLACEHOLDERS
            .iter()
            .find(|placeholder| portable.starts_with(*placeholder))?;
        let root = self.folder(placeholder)?;
        let relative = portable[placeholder.len()..].trim_start_matches('/');
        let relative = Path::new(relative);
        let is_safe = relative
            .components()
            .all(|component| matches!(component, Component::Normal(_)));
        (is_safe && !relative.as_os_str().is_empty()).then(|| root.join(relative))
    }
}

/// A matched file, or every file under a matched folder. Links are not
/// followed.
fn files_under(path: &Path) -> Vec<PathBuf> {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return Vec::new();
    };
    if metadata.is_file() {
        return vec![path.to_path_buf()];
    }
    if !metadata.is_dir() {
        return Vec::new();
    }
    let mut files = Vec::new();
    let mut pending = vec![path.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if file_type.is_file() {
                files.push(entry.path());
            }
        }
    }
    files
}

fn save_file(path: &Path, placeholder: &str, root: &Path) -> Option<SaveFile> {
    let relative = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = relative
        .components()
        .map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let metadata = std::fs::metadata(path).ok()?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|since| i64::try_from(since.as_secs()).ok())
        .unwrap_or(0);
    Some(SaveFile {
        path: path.to_path_buf(),
        portable: format!("{placeholder}/{}", parts.join("/")),
        size_bytes: metadata.len(),
        modified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::Manifest;
    use crate::manifest::tests::SAMPLE;

    pub(crate) fn prefix_context(temp: &Path) -> SaveContext {
        let drive_c = temp.join("prefix/drive_c");
        SaveContext {
            os: Os::Windows,
            store: Some("gog".to_owned()),
            install_dir: Some(temp.join("Games/Hollow Knight")),
            home: temp.join("home"),
            xdg_data: Some(temp.join("home/.local/share")),
            xdg_config: Some(temp.join("home/.config")),
            emulator_data: None,
            windows: Some(WindowsFolders::in_prefix(&drive_c, "steamuser")),
            user_name: "max".to_owned(),
        }
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn finds_windows_saves_inside_a_prefix() {
        let temp = tempfile::tempdir().unwrap();
        let context = prefix_context(temp.path());
        let low = temp
            .path()
            .join("prefix/drive_c/users/steamuser/AppData/LocalLow/Team Cherry/Hollow Knight");
        write(&low.join("user1.dat"), "slot 1");
        write(&low.join("76561198000000000/user2.dat"), "slot 2");
        write(&low.join("shaders.cache"), "not a save");

        let manifest = Manifest::parse(SAMPLE).unwrap();
        let game = manifest.find("Hollow Knight", None, None).unwrap();
        let files = context.find_files(game).unwrap();
        let portable: Vec<&str> = files.iter().map(|file| file.portable.as_str()).collect();
        assert_eq!(
            portable,
            [
                "<winLocalAppDataLow>/Team Cherry/Hollow Knight/76561198000000000/user2.dat",
                "<winLocalAppDataLow>/Team Cherry/Hollow Knight/user1.dat",
            ]
        );
        assert_eq!(files[1].size_bytes, 6);
    }

    #[test]
    fn store_conditions_pick_the_rules() {
        let temp = tempfile::tempdir().unwrap();
        let mut context = prefix_context(temp.path());
        context.store = Some("steam".to_owned());
        let low = temp
            .path()
            .join("prefix/drive_c/users/steamuser/AppData/LocalLow/Team Cherry/Hollow Knight");
        write(&low.join("123/user2.dat"), "slot 2");
        let manifest = Manifest::parse(SAMPLE).unwrap();
        let files = context
            .find_files(manifest.find("Hollow Knight", None, None).unwrap())
            .unwrap();
        assert!(
            files.is_empty(),
            "the GOG-only rule does not apply to a Steam copy"
        );
    }

    #[test]
    fn finds_linux_saves_and_base_saves() {
        let temp = tempfile::tempdir().unwrap();
        let celeste_dir = temp.path().join("Games/Celeste");
        write(&celeste_dir.join("Saves/0.celeste"), "windows copy");
        write(
            &temp
                .path()
                .join("home/.local/share/Celeste/Saves/0.celeste"),
            "linux copy",
        );
        let manifest = Manifest::parse(SAMPLE).unwrap();
        let celeste = manifest.find("Celeste", None, None).unwrap();

        let mut context = prefix_context(temp.path());
        context.install_dir = Some(celeste_dir);
        context.store = Some("steam".to_owned());
        let windows: Vec<String> = context
            .find_files(celeste)
            .unwrap()
            .into_iter()
            .map(|file| file.portable)
            .collect();
        assert_eq!(windows, ["<base>/Saves/0.celeste"]);

        context.os = Os::Linux;
        let linux: Vec<String> = context
            .find_files(celeste)
            .unwrap()
            .into_iter()
            .map(|file| file.portable)
            .collect();
        assert_eq!(linux, ["<xdgData>/Celeste/Saves/0.celeste"]);
    }

    #[test]
    fn restores_only_inside_known_folders() {
        let temp = tempfile::tempdir().unwrap();
        let context = prefix_context(temp.path());
        assert_eq!(
            context.target_of("<winAppData>/Game/save.dat"),
            Some(
                temp.path()
                    .join("prefix/drive_c/users/steamuser/AppData/Roaming/Game/save.dat")
            )
        );
        assert_eq!(context.target_of("<winAppData>/../../escape.dat"), None);
        assert_eq!(context.target_of("<unknown>/save.dat"), None);
        assert_eq!(context.target_of("/etc/passwd"), None);
        assert_eq!(context.target_of("<winAppData>/"), None);
    }

    #[test]
    fn folder_names_with_glob_characters_are_matched_literally() {
        let temp = tempfile::tempdir().unwrap();
        let mut context = prefix_context(temp.path());
        let folder = temp.path().join("Games/Celeste [GOG]");
        write(&folder.join("Saves/1.celeste"), "save");
        context.install_dir = Some(folder);
        let manifest = Manifest::parse(SAMPLE).unwrap();
        let files = context
            .find_files(manifest.find("Celeste", None, None).unwrap())
            .unwrap();
        assert_eq!(files.len(), 1);
    }
}
