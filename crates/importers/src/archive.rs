//! Safe extraction of zip, 7z, RAR and tar.gz archives: no absolute paths, no `..`, no
//! links, nothing written outside the target folder, and a cap on the
//! unpacked size so an archive bomb cannot fill the disk. Shared by emulator
//! installs in the launcher and game imports on the Depot.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

const COPY_BUFFER_BYTES: usize = 64 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    #[error("could not read or write {path}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("the archive is damaged or unsupported: {0}")]
    Unreadable(String),
    #[error("the archive tries to write outside its folder: {0}")]
    UnsafeEntry(String),
    #[error("the archive unpacks to more than the size limit")]
    TooLarge,
}

pub type Result<T> = std::result::Result<T, ArchiveError>;

fn io_error(path: &Path) -> impl FnOnce(std::io::Error) -> ArchiveError {
    let path = path.to_owned();
    move |source| ArchiveError::Io { path, source }
}

/// The archive formats Patina unpacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveKind {
    Zip,
    SevenZip,
    /// One RAR file, or the first volume of a set.
    Rar,
    TarGz,
}

impl ArchiveKind {
    /// Zip, 7z or RAR by extension, case-insensitive: what Depot imports take.
    pub fn of(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "zip" => Some(Self::Zip),
            "7z" => Some(Self::SevenZip),
            "rar" => Some(Self::Rar),
            _ => None,
        }
    }

    /// Also tar.gz, for programs the launcher downloads.
    pub fn of_download(path: &Path) -> Option<Self> {
        let name = path.file_name()?.to_str()?.to_ascii_lowercase();
        if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
            return Some(Self::TarGz);
        }
        Self::of(path)
    }
}

/// A relative path that stays inside the target folder, or an error.
pub fn safe_relative_path(name: &str) -> Result<PathBuf> {
    let normalized = name.replace('\\', "/");
    let path = Path::new(&normalized);
    let mut clean = PathBuf::new();
    for component in path.components() {
        match component {
            // A colon is a drive letter or an alternate data stream on Windows.
            Component::Normal(part) if part.to_string_lossy().contains(':') => {
                return Err(ArchiveError::UnsafeEntry(name.to_owned()));
            }
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ArchiveError::UnsafeEntry(name.to_owned()));
            }
        }
    }
    if clean.as_os_str().is_empty() {
        return Err(ArchiveError::UnsafeEntry(name.to_owned()));
    }
    Ok(clean)
}

/// Unpacks `archive_path` into `target`, which must exist, writing at most
/// `max_bytes`.
pub fn unpack(kind: ArchiveKind, archive_path: &Path, target: &Path, max_bytes: u64) -> Result<()> {
    match kind {
        ArchiveKind::Zip => unpack_zip(archive_path, target, max_bytes),
        ArchiveKind::SevenZip => unpack_7z(archive_path, target, max_bytes),
        ArchiveKind::Rar => unpack_rar(archive_path, target, max_bytes),
        ArchiveKind::TarGz => unpack_tar_gz(archive_path, target, max_bytes),
    }
}

/// Links of any kind are refused: a tar link can point anywhere.
pub fn unpack_tar_gz(archive_path: &Path, target: &Path, max_bytes: u64) -> Result<()> {
    let file = File::open(archive_path).map_err(io_error(archive_path))?;
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(file));
    let unreadable = |error: std::io::Error| ArchiveError::Unreadable(error.to_string());
    let mut budget = max_bytes;
    for entry in archive.entries().map_err(unreadable)? {
        let mut entry = entry.map_err(unreadable)?;
        let kind = entry.header().entry_type();
        let name = entry
            .path()
            .map_err(unreadable)?
            .to_string_lossy()
            .into_owned();
        if kind.is_symlink() || kind.is_hard_link() {
            return Err(ArchiveError::UnsafeEntry(name));
        }
        // `./` alone names the archive root.
        if kind.is_dir()
            && Path::new(&name)
                .components()
                .all(|part| part == Component::CurDir)
        {
            continue;
        }
        let relative = safe_relative_path(&name)?;
        let destination = target.join(&relative);
        if kind.is_dir() {
            std::fs::create_dir_all(&destination).map_err(io_error(&destination))?;
            continue;
        }
        if !kind.is_file() {
            continue;
        }
        let is_executable = entry.header().mode().is_ok_and(|mode| mode & 0o111 != 0);
        write_entry(&mut entry, &destination, &mut budget)?;
        if is_executable {
            mark_executable(&destination)?;
        }
    }
    Ok(())
}

pub fn unpack_zip(archive_path: &Path, target: &Path, max_bytes: u64) -> Result<()> {
    let file = File::open(archive_path).map_err(io_error(archive_path))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|error| ArchiveError::Unreadable(error.to_string()))?;
    let mut budget = max_bytes;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| ArchiveError::Unreadable(error.to_string()))?;
        let name = entry
            .name()
            .map_err(|error| ArchiveError::Unreadable(error.to_string()))?
            .into_owned();
        if entry.is_symlink() {
            return Err(ArchiveError::UnsafeEntry(name));
        }
        let relative = safe_relative_path(&name)?;
        let destination = target.join(&relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&destination).map_err(io_error(&destination))?;
            continue;
        }
        let is_executable = entry.unix_mode().is_some_and(|mode| mode & 0o111 != 0);
        write_entry(&mut entry, &destination, &mut budget)?;
        if is_executable {
            mark_executable(&destination)?;
        }
    }
    Ok(())
}

pub fn unpack_7z(archive_path: &Path, target: &Path, max_bytes: u64) -> Result<()> {
    let mut reader =
        sevenz_rust2::ArchiveReader::open(archive_path, sevenz_rust2::Password::empty())
            .map_err(|error| ArchiveError::Unreadable(error.to_string()))?;
    let mut budget = max_bytes;
    let mut failure: Option<ArchiveError> = None;
    reader
        .for_each_entries(|entry, data| {
            let result = (|| {
                let relative = safe_relative_path(entry.name())?;
                let destination = target.join(relative);
                if entry.is_directory() {
                    return std::fs::create_dir_all(&destination).map_err(io_error(&destination));
                }
                if !entry.has_stream() {
                    return Ok(());
                }
                write_entry(data, &destination, &mut budget)
            })();
            match result {
                Ok(()) => Ok(true),
                Err(error) => {
                    failure = Some(error);
                    Ok(false)
                }
            }
        })
        .map_err(|error| ArchiveError::Unreadable(error.to_string()))?;
    match failure {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// Every volume of the set `archive_path` starts, itself included, in order.
/// A single archive is a set of one.
pub fn rar_volumes(archive_path: &Path) -> Vec<PathBuf> {
    let set = rars::volume_name::find_set(archive_path);
    if set.is_empty() {
        vec![archive_path.to_owned()]
    } else {
        set
    }
}

/// The files that make up an archive: itself, and for RAR every volume.
pub fn volumes(archive_path: &Path) -> Vec<PathBuf> {
    match ArchiveKind::of(archive_path) {
        Some(ArchiveKind::Rar) => rar_volumes(archive_path),
        _ => vec![archive_path.to_owned()],
    }
}

/// The first volume of the RAR set in which `path` is a later one.
pub fn first_volume_of(path: &Path) -> Option<PathBuf> {
    rars::volume_name::find_first(path)
}

/// The names inside an archive, without unpacking it; none when it cannot be
/// read. They are not checked: use [`safe_relative_path`] before any use as
/// a path.
pub fn entry_names(archive_path: &Path) -> Vec<PathBuf> {
    match ArchiveKind::of(archive_path) {
        Some(ArchiveKind::Zip) => {
            let Ok(file) = File::open(archive_path) else {
                return Vec::new();
            };
            let Ok(mut zip) = zip::ZipArchive::new(file) else {
                return Vec::new();
            };
            (0..zip.len())
                .filter_map(|index| {
                    let entry = zip.by_index(index).ok()?;
                    Some(PathBuf::from(entry.name().ok()?.into_owned()))
                })
                .collect()
        }
        Some(ArchiveKind::SevenZip) => {
            let password = sevenz_rust2::Password::empty();
            sevenz_rust2::ArchiveReader::open(archive_path, password)
                .map(|reader| {
                    let files = reader.archive().files.iter();
                    files
                        .map(|file| listed(file.name(), file.is_directory()))
                        .collect()
                })
                .unwrap_or_default()
        }
        Some(ArchiveKind::Rar) => rar_volumes(archive_path)
            .iter()
            .filter_map(|volume| rars::ArchiveReader::read_path(volume).ok())
            .flat_map(|archive| {
                archive
                    .members()
                    .map(|member| listed(&member.meta.name_lossy(), member.meta.is_directory))
                    .collect::<Vec<_>>()
            })
            .collect(),
        Some(ArchiveKind::TarGz) | None => Vec::new(),
    }
}

/// Folders end with a slash, as zip lists them.
fn listed(name: &str, is_directory: bool) -> PathBuf {
    let name = name.replace('\\', "/");
    if is_directory && !name.ends_with('/') {
        PathBuf::from(format!("{name}/"))
    } else {
        PathBuf::from(name)
    }
}

/// Links are left out by the reader, so none is ever made. Every volume of a
/// set is read from beside the first one.
pub fn unpack_rar(archive_path: &Path, target: &Path, max_bytes: u64) -> Result<()> {
    let unreadable = |error: rars::Error| ArchiveError::Unreadable(error.to_string());
    let archives = rar_volumes(archive_path)
        .iter()
        .map(rars::ArchiveReader::read_path)
        .collect::<rars::Result<Vec<_>>>()
        .map_err(unreadable)?;
    let budget = Arc::new(Mutex::new(RarBudget {
        left: max_bytes,
        is_over: false,
    }));
    let mut failure: Option<ArchiveError> = None;
    let result = rars::extract_volumes_to(&archives, None, |entry| {
        let opened = open_rar_entry(entry, target, &budget);
        opened.map_err(|error| {
            let stopped = std::io::Error::other(error.to_string());
            failure = Some(error);
            stopped.into()
        })
    });
    if budget.lock().expect("never poisoned").is_over {
        return Err(ArchiveError::TooLarge);
    }
    match failure {
        Some(error) => Err(error),
        None => result.map_err(unreadable),
    }
}

/// What is left of the size limit, shared by every file of the archive.
struct RarBudget {
    left: u64,
    is_over: bool,
}

struct RarOutput {
    file: File,
    budget: Arc<Mutex<RarBudget>>,
}

impl Write for RarOutput {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        {
            let mut budget = self.budget.lock().expect("never poisoned");
            let Some(left) = budget.left.checked_sub(bytes.len() as u64) else {
                budget.is_over = true;
                return Err(std::io::Error::other("over the size limit"));
            };
            budget.left = left;
        }
        self.file.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

fn open_rar_entry(
    entry: &rars::ExtractedEntryMeta,
    target: &Path,
    budget: &Arc<Mutex<RarBudget>>,
) -> Result<Box<dyn Write>> {
    let destination = target.join(safe_relative_path(&entry.name_lossy())?);
    if entry.is_directory {
        std::fs::create_dir_all(&destination).map_err(io_error(&destination))?;
        return Ok(Box::new(std::io::sink()));
    }
    let file = create_file(&destination)?;
    Ok(Box::new(RarOutput {
        file,
        budget: Arc::clone(budget),
    }))
}

/// The file at `destination`, with its folders, never through a link.
fn create_file(destination: &Path) -> Result<File> {
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent).map_err(io_error(parent))?;
    }
    // Never write through a link that an earlier entry or someone else left.
    if std::fs::symlink_metadata(destination).is_ok_and(|metadata| metadata.is_symlink()) {
        return Err(ArchiveError::UnsafeEntry(destination.display().to_string()));
    }
    File::create(destination).map_err(io_error(destination))
}

fn write_entry(reader: &mut dyn Read, destination: &Path, budget: &mut u64) -> Result<()> {
    let mut output = create_file(destination)?;
    let mut buffer = vec![0_u8; COPY_BUFFER_BYTES];
    loop {
        let read = reader.read(&mut buffer).map_err(io_error(destination))?;
        if read == 0 {
            break;
        }
        let read_bytes = read as u64;
        if read_bytes > *budget {
            return Err(ArchiveError::TooLarge);
        }
        *budget -= read_bytes;
        output
            .write_all(&buffer[..read])
            .map_err(io_error(destination))?;
    }
    Ok(())
}

/// Sets the executable bits on Unix; nothing to do on Windows.
pub fn mark_executable(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        const EXECUTABLE: u32 = 0o755;
        let mut permissions = std::fs::metadata(path)
            .map_err(io_error(path))?
            .permissions();
        // Network shares often show every file as executable and refuse a change.
        if permissions.mode() & EXECUTABLE == EXECUTABLE {
            return Ok(());
        }
        permissions.set_mode(permissions.mode() | EXECUTABLE);
        std::fs::set_permissions(path, permissions).map_err(io_error(path))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;

    const LIMIT: u64 = 1024 * 1024;

    fn write_zip(path: &Path, files: &[(&str, &[u8])]) {
        let mut writer = zip::ZipWriter::new(File::create(path).unwrap());
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in files {
            writer.start_file(*name, options).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap();
    }

    fn write_tar_gz(
        path: &Path,
        build: impl FnOnce(&mut tar::Builder<flate2::write::GzEncoder<File>>),
    ) {
        let encoder =
            flate2::write::GzEncoder::new(File::create(path).unwrap(), flate2::Compression::fast());
        let mut builder = tar::Builder::new(encoder);
        build(&mut builder);
        builder.into_inner().unwrap().finish().unwrap();
    }

    fn file_header(size: usize, mode: u32) -> tar::Header {
        let mut header = tar::Header::new_gnu();
        header.set_size(size as u64);
        header.set_mode(mode);
        header.set_entry_type(tar::EntryType::Regular);
        header
    }

    #[test]
    fn tar_gz_unpacks_files_and_refuses_links_and_bombs() {
        let folder = tempfile::tempdir().unwrap();
        let archive = folder.path().join("port.tar.gz");
        write_tar_gz(&archive, |builder| {
            let data = b"#!/bin/sh\n";
            let mut header = file_header(data.len(), 0o755);
            builder
                .append_data(&mut header, "pd/pd.x86_64", &data[..])
                .unwrap();
        });
        assert_eq!(ArchiveKind::of_download(&archive), Some(ArchiveKind::TarGz));
        assert_eq!(ArchiveKind::of(&archive), None);
        let target = folder.path().join("out");
        std::fs::create_dir_all(&target).unwrap();
        unpack(ArchiveKind::TarGz, &archive, &target, LIMIT).unwrap();
        assert!(target.join("pd/pd.x86_64").is_file());
        assert!(matches!(
            unpack_tar_gz(&archive, &target, 2),
            Err(ArchiveError::TooLarge)
        ));

        let linked = folder.path().join("linked.tar.gz");
        write_tar_gz(&linked, |builder| {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(tar::EntryType::Symlink);
            header.set_size(0);
            builder.append_link(&mut header, "escape", "/etc").unwrap();
        });
        assert!(matches!(
            unpack_tar_gz(&linked, &target, LIMIT),
            Err(ArchiveError::UnsafeEntry(_))
        ));
    }

    #[test]
    fn rar_unpacks_sets_and_refuses_bombs() {
        let folder = tempfile::tempdir().unwrap();
        let data: Vec<u8> = (0..60_000_u32).flat_map(u32::to_le_bytes).collect();
        let mut builder = rars::Builder::new(rars::ArchiveVersion::Rar50);
        builder
            .add_directory(b"Quest".to_vec(), None, None)
            .unwrap();
        builder
            .add_bytes(b"Quest/quest.exe".to_vec(), data.clone(), None, None)
            .unwrap();
        let single = folder.path().join("quest.RAR");
        std::fs::write(&single, builder.to_bytes().unwrap()).unwrap();
        assert_eq!(ArchiveKind::of(&single), Some(ArchiveKind::Rar));
        assert!(entry_names(&single).contains(&PathBuf::from("Quest/quest.exe")));
        let target = folder.path().join("single");
        std::fs::create_dir_all(&target).unwrap();
        unpack(ArchiveKind::Rar, &single, &target, LIMIT).unwrap();
        assert_eq!(std::fs::read(target.join("Quest/quest.exe")).unwrap(), data);
        assert!(matches!(
            unpack_rar(&single, &target, 100),
            Err(ArchiveError::TooLarge)
        ));

        let parts = builder
            .store(true)
            .volume_size(Some(100_000))
            .build_volumes(None)
            .unwrap();
        assert!(parts.len() > 1);
        for (index, part) in parts.iter().enumerate() {
            let name = format!("set.part{}.rar", index + 1);
            std::fs::write(folder.path().join(name), part).unwrap();
        }
        let first = folder.path().join("set.part1.rar");
        assert_eq!(volumes(&first).len(), parts.len());
        assert_eq!(
            first_volume_of(&folder.path().join("set.part2.rar")),
            Some(first.clone())
        );
        let target = folder.path().join("set");
        std::fs::create_dir_all(&target).unwrap();
        unpack(ArchiveKind::Rar, &first, &target, LIMIT).unwrap();
        assert_eq!(std::fs::read(target.join("Quest/quest.exe")).unwrap(), data);
    }

    #[test]
    fn rejects_paths_that_leave_the_folder() {
        for name in [
            "../x",
            "/etc/passwd",
            "a/../../b",
            "C:\\Windows\\x",
            "\\\\server\\x",
            ".",
            "",
        ] {
            assert!(safe_relative_path(name).is_err(), "{name}");
        }
        assert_eq!(
            safe_relative_path("a/./b\\c.exe").unwrap(),
            Path::new("a/b/c.exe")
        );
    }

    #[test]
    fn knows_archives_by_extension() {
        assert_eq!(
            ArchiveKind::of(Path::new("Game.ZIP")),
            Some(ArchiveKind::Zip)
        );
        assert_eq!(
            ArchiveKind::of(Path::new("game.7z")),
            Some(ArchiveKind::SevenZip)
        );
        assert_eq!(ArchiveKind::of(Path::new("game.iso")), None);
    }

    #[test]
    fn unpacks_a_zip() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("game.zip");
        write_zip(
            &archive,
            &[("Game/game.exe", b"program"), ("Game/data/a.pak", b"data")],
        );
        let target = dir.path().join("out");
        std::fs::create_dir(&target).unwrap();
        unpack(ArchiveKind::Zip, &archive, &target, LIMIT).unwrap();
        assert_eq!(
            std::fs::read(target.join("Game/game.exe")).unwrap(),
            b"program"
        );
        assert_eq!(
            std::fs::read(target.join("Game/data/a.pak")).unwrap(),
            b"data"
        );
    }

    #[test]
    fn refuses_a_zip_that_escapes() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("evil.zip");
        write_zip(&archive, &[("ok.txt", b"1"), ("../escaped.txt", b"2")]);
        let target = dir.path().join("out");
        std::fs::create_dir(&target).unwrap();
        assert!(matches!(
            unpack_zip(&archive, &target, LIMIT),
            Err(ArchiveError::UnsafeEntry(_))
        ));
        assert!(!dir.path().join("escaped.txt").exists());
    }

    #[test]
    fn stops_at_the_size_limit() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("bomb.zip");
        let big = vec![0_u8; 4096];
        write_zip(&archive, &[("a.bin", &big), ("b.bin", &big)]);
        let target = dir.path().join("out");
        std::fs::create_dir(&target).unwrap();
        assert!(matches!(
            unpack_zip(&archive, &target, 6000),
            Err(ArchiveError::TooLarge)
        ));
    }

    #[cfg(unix)]
    #[test]
    fn never_writes_through_a_link_in_the_target() {
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside.txt");
        std::fs::write(&outside, b"keep").unwrap();
        let target = dir.path().join("out");
        std::fs::create_dir(&target).unwrap();
        std::os::unix::fs::symlink(&outside, target.join("file.txt")).unwrap();
        let archive = dir.path().join("game.zip");
        write_zip(&archive, &[("file.txt", b"overwrite")]);
        assert!(unpack_zip(&archive, &target, LIMIT).is_err());
        assert_eq!(std::fs::read(&outside).unwrap(), b"keep");
    }
}
