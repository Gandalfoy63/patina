//! Windows' list of installed programs (the Uninstall registry keys), which
//! EA and Battle.net games are found in. Empty on other systems.

use std::path::PathBuf;

/// One installed program, as Windows lists it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UninstallEntry {
    pub display_name: String,
    pub publisher: String,
    pub install_location: Option<PathBuf>,
    pub uninstall_string: String,
}

/// Every installed program for the machine and the current user, 64-bit
/// and 32-bit views.
#[cfg(windows)]
pub fn entries() -> Vec<UninstallEntry> {
    const KEYS: [&str; 2] = [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let hives = [
        windows_registry::LOCAL_MACHINE,
        windows_registry::CURRENT_USER,
    ];
    let mut entries = Vec::new();
    for hive in hives {
        for path in KEYS {
            let Ok(programs) = hive.open(path) else {
                continue;
            };
            let Ok(names) = programs.keys() else {
                continue;
            };
            for name in names {
                let Ok(program) = programs.open(&name) else {
                    continue;
                };
                let text = |value: &str| program.get_string(value).unwrap_or_default();
                let display_name = text("DisplayName");
                if display_name.trim().is_empty() {
                    continue;
                }
                let install_location = text("InstallLocation");
                entries.push(UninstallEntry {
                    display_name: display_name.trim().to_owned(),
                    publisher: text("Publisher"),
                    install_location: (!install_location.trim().is_empty())
                        .then(|| PathBuf::from(install_location.trim().trim_matches('"'))),
                    uninstall_string: text("UninstallString"),
                });
            }
        }
    }
    entries
}

#[cfg(not(windows))]
pub fn entries() -> Vec<UninstallEntry> {
    Vec::new()
}

/// A string value under `HKEY_LOCAL_MACHINE`, looked up in the 64-bit and
/// then the 32-bit view.
#[cfg(windows)]
pub fn machine_string(path: &str, value: &str) -> Option<String> {
    let wow = path.replacen(r"SOFTWARE\", r"SOFTWARE\WOW6432Node\", 1);
    [path.to_owned(), wow].iter().find_map(|path| {
        windows_registry::LOCAL_MACHINE
            .open(path)
            .ok()?
            .get_string(value)
            .ok()
    })
}

/// The subkeys of a `HKEY_LOCAL_MACHINE` key with one string value of
/// each, from the 64-bit and the 32-bit view.
#[cfg(windows)]
pub fn machine_subkey_strings(path: &str, value: &str) -> Vec<(String, String)> {
    let wow = path.replacen(r"SOFTWARE\", r"SOFTWARE\WOW6432Node\", 1);
    let mut found: Vec<(String, String)> = Vec::new();
    for path in [path.to_owned(), wow] {
        let Ok(key) = windows_registry::LOCAL_MACHINE.open(&path) else {
            continue;
        };
        let Ok(names) = key.keys() else {
            continue;
        };
        for name in names {
            let Some(text) = key
                .open(&name)
                .ok()
                .and_then(|sub| sub.get_string(value).ok())
            else {
                continue;
            };
            if !found.iter().any(|(known, _)| known == &name) {
                found.push((name, text));
            }
        }
    }
    found
}
