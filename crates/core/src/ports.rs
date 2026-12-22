//! Native PC ports built from decompilation and recompilation projects
//! (section 8.16). This list is data: each row was checked against the
//! project's GitHub releases on the date it carries. A port is installed
//! only from its official releases, only when its asset publishes a SHA-256
//! digest, and it extracts its assets from the user's own ROM: Patina never
//! downloads game assets.

use crate::platform::Platform;

/// How a port gets the user's ROM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomSetup {
    /// The port asks for the ROM when it first starts.
    AskedByPort,
    /// The port looks for the ROM next to its program; Patina copies it there.
    BesideProgram,
    /// The port reads the ROM from this path, relative to its program's
    /// folder; Patina copies it there.
    CopiedTo(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativePort {
    pub id: &'static str,
    pub name: &'static str,
    /// `owner/repository` on GitHub.
    pub repository: &'static str,
    pub platform: Platform,
    /// Titles of the game the port replaces, as stores and metadata name it.
    pub titles: &'static [&'static str],
    /// The end of the release asset's name, case ignored.
    pub windows_asset: Option<&'static str>,
    pub linux_asset: Option<&'static str>,
    /// File stems of the port's program, lowercase, tried in order.
    pub programs: &'static [&'static str],
    pub rom_setup: RomSetup,
    /// Which dump the port accepts, in English for the port's own docs.
    pub rom_note: &'static str,
    /// When this row was checked against the project.
    pub checked_on: &'static str,
}

pub const NATIVE_PORTS: &[NativePort] = &[
    NativePort {
        id: "ship-of-harkinian",
        name: "Ship of Harkinian",
        repository: "HarbourMasters/Shipwright",
        platform: Platform::N64,
        titles: &["The Legend of Zelda: Ocarina of Time"],
        windows_asset: Some("-win64.zip"),
        linux_asset: Some(".appimage"),
        programs: &["soh"],
        rom_setup: RomSetup::BesideProgram,
        rom_note: "A supported Ocarina of Time ROM, listed in the project's supportedHashes.json.",
        checked_on: "2026-12-22",
    },
    NativePort {
        id: "2ship2harkinian",
        name: "2 Ship 2 Harkinian",
        repository: "2ship2harkinian/2ship2harkinian",
        platform: Platform::N64,
        titles: &["The Legend of Zelda: Majora's Mask"],
        windows_asset: Some("-win64.zip"),
        linux_asset: Some("-linux.zip"),
        programs: &["2ship"],
        rom_setup: RomSetup::BesideProgram,
        rom_note: "A supported Majora's Mask ROM, listed in the project's supportedHashes.json.",
        checked_on: "2026-12-22",
    },
    NativePort {
        id: "zelda64recomp",
        name: "Zelda 64: Recompiled",
        repository: "Zelda64Recomp/Zelda64Recomp",
        platform: Platform::N64,
        titles: &["The Legend of Zelda: Majora's Mask"],
        windows_asset: Some("-windows.zip"),
        linux_asset: Some("-linux-x64.zip"),
        programs: &["zelda64recompiled"],
        rom_setup: RomSetup::AskedByPort,
        rom_note: "The North American N64 Majora's Mask ROM.",
        checked_on: "2026-12-22",
    },
    NativePort {
        id: "spaghettikart",
        name: "SpaghettiKart",
        repository: "HarbourMasters/SpaghettiKart",
        platform: Platform::N64,
        titles: &["Mario Kart 64"],
        windows_asset: Some("spaghetti-windows.zip"),
        linux_asset: Some("spaghetti-linux.zip"),
        programs: &["spaghettify", "spaghetti"],
        rom_setup: RomSetup::AskedByPort,
        rom_note: "The US Mario Kart 64 ROM.",
        checked_on: "2026-12-22",
    },
    NativePort {
        id: "ghostship",
        name: "Ghostship",
        repository: "HarbourMasters/Ghostship",
        platform: Platform::N64,
        titles: &["Super Mario 64"],
        windows_asset: Some("-win64.zip"),
        linux_asset: Some("-linux.zip"),
        programs: &["ghostship"],
        rom_setup: RomSetup::AskedByPort,
        rom_note: "The US or Japanese Super Mario 64 ROM.",
        checked_on: "2026-12-22",
    },
    NativePort {
        id: "perfect-dark",
        name: "Perfect Dark PC port",
        repository: "perfect-dark-pc-port/perfect_dark",
        platform: Platform::N64,
        titles: &["Perfect Dark"],
        windows_asset: Some("pd-x86_64-windows.zip"),
        linux_asset: Some("pd-x86_64-linux.tar.gz"),
        programs: &["pd.x86_64", "pd"],
        rom_setup: RomSetup::CopiedTo("data/pd.ntsc-final.z64"),
        rom_note: "The NTSC final Perfect Dark ROM (MD5 e03b088b6ac9e0080440efed07c1e40f).",
        checked_on: "2026-12-22",
    },
];

/// Lowercase letters and digits only, without the word "the" (No-Intro
/// writes "Legend of Zelda, The") and without bracketed region or revision
/// tags, so store and file names compare.
pub fn normalized_title(title: &str) -> String {
    let mut depth: u32 = 0;
    let mut kept = String::new();
    for character in title.chars() {
        match character {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 && character.is_alphanumeric() => {
                kept.extend(character.to_lowercase());
            }
            _ if depth == 0 => kept.push(' '),
            _ => {}
        }
    }
    kept.split_whitespace()
        .filter(|word| *word != "the")
        .collect()
}

/// The ports that replace a game of `platform` called `title`.
pub fn ports_for(platform: Platform, title: &str) -> Vec<&'static NativePort> {
    let wanted = normalized_title(title);
    NATIVE_PORTS
        .iter()
        .filter(|port| port.platform == platform)
        .filter(|port| {
            port.titles
                .iter()
                .any(|name| normalized_title(name) == wanted)
        })
        .collect()
}

pub fn port(id: &str) -> Option<&'static NativePort> {
    NATIVE_PORTS.iter().find(|port| port.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_match_across_stores_and_file_names() {
        assert_eq!(
            normalized_title("Legend of Zelda, The - Majora's Mask (USA) [!]"),
            normalized_title("The Legend of Zelda: Majora's Mask")
        );
        let ports = ports_for(Platform::N64, "The Legend of Zelda: Majora's Mask (USA)");
        let ids: Vec<&str> = ports.iter().map(|port| port.id).collect();
        assert_eq!(ids, ["2ship2harkinian", "zelda64recomp"]);
        assert!(ports_for(Platform::Snes, "Super Mario 64").is_empty());
        assert!(ports_for(Platform::N64, "Super Mario 64 DS").is_empty());
    }

    #[test]
    fn every_port_has_a_unique_id_and_an_asset() {
        for (index, port) in NATIVE_PORTS.iter().enumerate() {
            assert!(
                NATIVE_PORTS[..index]
                    .iter()
                    .all(|other| other.id != port.id)
            );
            assert!(port.windows_asset.is_some() || port.linux_asset.is_some());
            assert!(port.repository.split('/').count() == 2);
            assert!(!port.programs.is_empty());
        }
    }
}
