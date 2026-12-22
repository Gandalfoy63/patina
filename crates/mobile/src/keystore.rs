//! The Depot key lives in the system keystore: Android's Keystore on the
//! phone (keyring-core with android-native-keyring-store), the desktop
//! keyring in development builds. Never in a file.

#[cfg(target_os = "android")]
use keyring_core::Error as KeyError;

#[cfg(not(target_os = "android"))]
use keyring::Error as KeyError;

use crate::error::{MobileError, MobileErrorCode, MobileResult};

const SERVICE: &str = "app.patina.companion";
const ACCOUNT: &str = "depot-key";

fn unavailable(error: impl std::fmt::Display) -> MobileError {
    tracing::warn!(%error, "the keystore is unavailable");
    MobileError::new(
        MobileErrorCode::KeystoreUnavailable,
        "the keystore is unavailable",
    )
}

#[cfg(target_os = "android")]
fn entry() -> MobileResult<keyring_core::Entry> {
    use std::sync::OnceLock;
    static STORE: OnceLock<Result<(), String>> = OnceLock::new();
    // Tauri has set up the Android context by the time a command runs.
    STORE
        .get_or_init(|| {
            android_native_keyring_store::Store::new()
                .map(|store| keyring_core::set_default_store(store))
                .map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(unavailable)?;
    keyring_core::Entry::new(SERVICE, ACCOUNT).map_err(unavailable)
}

#[cfg(not(target_os = "android"))]
fn entry() -> MobileResult<keyring::Entry> {
    keyring::Entry::new(SERVICE, ACCOUNT).map_err(unavailable)
}

pub fn load_key() -> MobileResult<Option<String>> {
    match entry()?.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(KeyError::NoEntry) => Ok(None),
        Err(error) => Err(unavailable(error)),
    }
}

pub fn save_key(key: &str) -> MobileResult<()> {
    entry()?.set_password(key).map_err(unavailable)
}

pub fn delete_key() -> MobileResult<()> {
    match entry()?.delete_credential() {
        Ok(()) | Err(KeyError::NoEntry) => Ok(()),
        Err(error) => Err(unavailable(error)),
    }
}
