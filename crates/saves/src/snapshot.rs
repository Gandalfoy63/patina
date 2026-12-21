//! Save snapshots: a zip of a game's save files, each under its portable
//! path, with an index (`patina-save.json`) recording sizes and modified
//! times. Restoring writes each file to where its portable path points on
//! this computer, through a temporary file, and keeps its modified time.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;

use crate::SaveError;
use crate::resolve::{SaveContext, SaveFile};

const INDEX_NAME: &str = "patina-save.json";
const FORMAT_VERSION: u32 = 1;
/// Ceiling for one restored file and for the whole snapshot, so a damaged or
/// hostile archive cannot fill the disk.
const MAX_ENTRY_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_ENTRIES: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotIndex {
    pub format: u32,
    pub files: Vec<IndexedFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexedFile {
    pub portable: String,
    pub size_bytes: u64,
    /// Unix seconds.
    pub modified: i64,
}

/// What a finished snapshot holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotSummary {
    pub file_count: usize,
    pub size_bytes: u64,
    /// The newest save file's modified time, Unix seconds.
    pub saved_at: i64,
    /// SHA-256 of the archive, hex.
    pub checksum: String,
}

/// The newest modified time of `files`, Unix seconds.
pub fn newest_modified(files: &[SaveFile]) -> Option<i64> {
    files.iter().map(|file| file.modified).max()
}

/// Writes `files` into a new archive at `destination` (blocking).
pub fn create(files: &[SaveFile], destination: &Path) -> Result<SnapshotSummary, SaveError> {
    if files.is_empty() {
        return Err(SaveError::NothingToSave);
    }
    let temporary = destination.with_extension("partial");
    let result = write_archive(files, &temporary);
    if let Err(error) = result {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    std::fs::rename(&temporary, destination)?;
    Ok(SnapshotSummary {
        file_count: files.len(),
        size_bytes: std::fs::metadata(destination)?.len(),
        saved_at: newest_modified(files).unwrap_or(0),
        checksum: checksum(destination)?,
    })
}

fn write_archive(files: &[SaveFile], path: &Path) -> Result<(), SaveError> {
    let mut writer = zip::ZipWriter::new(File::create(path)?);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut index = SnapshotIndex {
        format: FORMAT_VERSION,
        files: Vec::with_capacity(files.len()),
    };
    for file in files {
        writer.start_file(file.portable.as_str(), options)?;
        let mut source = File::open(&file.path)?;
        std::io::copy(&mut source, &mut writer)?;
        index.files.push(IndexedFile {
            portable: file.portable.clone(),
            size_bytes: file.size_bytes,
            modified: file.modified,
        });
    }
    writer.start_file(INDEX_NAME, options)?;
    writer.write_all(
        &serde_json::to_vec_pretty(&index)
            .map_err(|error| SaveError::Archive(error.to_string()))?,
    )?;
    writer.finish()?;
    Ok(())
}

/// SHA-256 of a file, hex (blocking).
pub fn checksum(path: &Path) -> Result<String, SaveError> {
    let mut hasher = Sha256::new();
    let mut file = File::open(path)?;
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

pub fn read_index(archive: &Path) -> Result<SnapshotIndex, SaveError> {
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    let mut entry = zip.by_name(INDEX_NAME)?;
    let mut text = String::new();
    entry
        .by_ref()
        .take(MAX_ENTRY_BYTES)
        .read_to_string(&mut text)?;
    let index: SnapshotIndex =
        serde_json::from_str(&text).map_err(|error| SaveError::Archive(error.to_string()))?;
    if index.format != FORMAT_VERSION || index.files.len() > MAX_ENTRIES {
        return Err(SaveError::Archive("unsupported snapshot".to_owned()));
    }
    Ok(index)
}

/// Writes every file of `archive` to its place under `context` (blocking).
/// Files whose folder has no counterpart here are skipped; returns how many
/// were restored.
pub fn restore(archive: &Path, context: &SaveContext) -> Result<usize, SaveError> {
    let index = read_index(archive)?;
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    let mut restored = 0;
    for file in &index.files {
        let Some(target) = context.target_of(&file.portable) else {
            tracing::warn!("a save file has no place on this computer, skipping it");
            continue;
        };
        let mut entry = zip.by_name(&file.portable)?;
        if entry.size() > MAX_ENTRY_BYTES {
            return Err(SaveError::TooLarge);
        }
        write_file(&target, &mut entry, file.modified)?;
        restored += 1;
    }
    Ok(restored)
}

fn write_file(target: &Path, source: &mut impl Read, modified: i64) -> Result<(), SaveError> {
    let folder = target
        .parent()
        .ok_or_else(|| SaveError::Archive("a save file has no folder".to_owned()))?;
    std::fs::create_dir_all(folder)?;
    // A link at the target could send the write elsewhere.
    if std::fs::symlink_metadata(target).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err(SaveError::Archive("a save file is a link".to_owned()));
    }
    let temporary = partial_path(target);
    let result = (|| -> Result<(), SaveError> {
        let mut output = File::create(&temporary)?;
        let written = std::io::copy(&mut source.take(MAX_ENTRY_BYTES + 1), &mut output)?;
        if written > MAX_ENTRY_BYTES {
            return Err(SaveError::TooLarge);
        }
        output.sync_all()?;
        if let Ok(seconds) = u64::try_from(modified) {
            output.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds))?;
        }
        Ok(())
    })();
    if let Err(error) = result {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    std::fs::rename(&temporary, target)?;
    Ok(())
}

fn partial_path(target: &Path) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".patina-partial");
    target.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{Manifest, Os};
    use crate::resolve::WindowsFolders;

    const MANIFEST: &str = r#"
Hades:
  files:
    "<winDocuments>/Saved Games/Hades":
      tags:
        - save
      when:
        - os: windows
"#;

    fn context(root: &Path) -> SaveContext {
        SaveContext {
            os: Os::Windows,
            store: Some("epic".to_owned()),
            install_dir: None,
            home: root.join("home"),
            xdg_data: None,
            xdg_config: None,
            emulator_data: None,
            windows: Some(WindowsFolders::in_prefix(
                &root.join("drive_c"),
                "steamuser",
            )),
            user_name: "max".to_owned(),
        }
    }

    #[test]
    fn snapshots_and_restores_saves_on_another_computer() {
        let first = tempfile::tempdir().unwrap();
        let saves = first
            .path()
            .join("drive_c/users/steamuser/Documents/Saved Games/Hades");
        std::fs::create_dir_all(saves.join("Profile1")).unwrap();
        std::fs::write(saves.join("Profile1.sav"), "run 42").unwrap();
        std::fs::write(saves.join("Profile1/Profile1_Temp.sav"), "temp").unwrap();

        let manifest = Manifest::parse(MANIFEST).unwrap();
        let game = manifest.find("Hades", None, None).unwrap();
        let files = context(first.path()).find_files(game).unwrap();
        assert_eq!(files.len(), 2);

        let archive = first.path().join("snapshot.zip");
        let summary = create(&files, &archive).unwrap();
        assert_eq!(summary.file_count, 2);
        assert_eq!(summary.checksum.len(), 64);
        assert_eq!(summary.saved_at, newest_modified(&files).unwrap());
        assert!(!archive.with_extension("partial").exists());

        let second = tempfile::tempdir().unwrap();
        let restored = restore(&archive, &context(second.path())).unwrap();
        assert_eq!(restored, 2);
        let target = second
            .path()
            .join("drive_c/users/steamuser/Documents/Saved Games/Hades");
        assert_eq!(
            std::fs::read_to_string(target.join("Profile1.sav")).unwrap(),
            "run 42"
        );
        let modified = std::fs::metadata(target.join("Profile1.sav"))
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert_eq!(
            i64::try_from(modified).unwrap(),
            files
                .iter()
                .find(|file| file.portable.ends_with("Profile1.sav"))
                .unwrap()
                .modified
        );
    }

    #[test]
    fn refuses_entries_that_leave_their_folder() {
        let temp = tempfile::tempdir().unwrap();
        let archive = temp.path().join("evil.zip");
        let mut writer = zip::ZipWriter::new(File::create(&archive).unwrap());
        let options = SimpleFileOptions::default();
        writer
            .start_file("<winAppData>/../../../escaped.txt", options)
            .unwrap();
        writer.write_all(b"nope").unwrap();
        let index = SnapshotIndex {
            format: FORMAT_VERSION,
            files: vec![IndexedFile {
                portable: "<winAppData>/../../../escaped.txt".to_owned(),
                size_bytes: 4,
                modified: 0,
            }],
        };
        writer.start_file(INDEX_NAME, options).unwrap();
        writer
            .write_all(&serde_json::to_vec(&index).unwrap())
            .unwrap();
        writer.finish().unwrap();

        let restored = restore(&archive, &context(temp.path())).unwrap();
        assert_eq!(restored, 0);
        assert!(!temp.path().join("escaped.txt").exists());
    }

    #[test]
    fn an_empty_save_folder_makes_no_snapshot() {
        let temp = tempfile::tempdir().unwrap();
        assert!(matches!(
            create(&[], &temp.path().join("x.zip")),
            Err(SaveError::NothingToSave)
        ));
    }
}
