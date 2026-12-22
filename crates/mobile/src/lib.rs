//! Patina's phone companion (`docs/decisions.md`, milestone 13): link to
//! the Depot with a key of one's own, browse its games, and install one on
//! one of one's own PCs and drives, with the progress each PC reports. The
//! key is in the keystore; the Depot address and certificate fingerprint,
//! which are not secret, are in the app's data folder.

mod depot;
mod error;
mod keystore;

use std::path::PathBuf;
use std::sync::Mutex;

use patina_core::api::DepotGame;
use patina_core::remote::{Device, NewRemoteInstall, RemoteInstall};
use serde::{Deserialize, Serialize};
use tauri::{Manager, State};
use ts_rs::TS;

use crate::depot::DepotClient;
use crate::error::{MobileError, MobileErrorCode, MobileResult};

const LINK_FILE: &str = "depot.json";

/// What the phone keeps about its Depot, besides the key.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SavedLink {
    url: String,
    fingerprint: Option<String>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct MobileStatus {
    pub is_linked: bool,
    pub depot_name: Option<String>,
    pub display_name: Option<String>,
}

#[derive(Default)]
struct MobileState {
    client: Mutex<Option<DepotClient>>,
}

fn link_path(app: &tauri::AppHandle) -> MobileResult<PathBuf> {
    let folder = app
        .path()
        .app_data_dir()
        .map_err(|error| MobileError::new(MobileErrorCode::Internal, error.to_string()))?;
    Ok(folder.join(LINK_FILE))
}

fn read_link(app: &tauri::AppHandle) -> MobileResult<Option<SavedLink>> {
    let path = link_path(app)?;
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|error| MobileError::new(MobileErrorCode::Internal, error.to_string()))
}

fn write_link(app: &tauri::AppHandle, link: &SavedLink) -> MobileResult<()> {
    let path = link_path(app)?;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let text = serde_json::to_vec(link)
        .map_err(|error| MobileError::new(MobileErrorCode::Internal, error.to_string()))?;
    let partial = path.with_extension("json.partial");
    std::fs::write(&partial, text)?;
    std::fs::rename(&partial, &path)?;
    Ok(())
}

/// The linked Depot's client, built once from the saved link and key.
fn client(app: &tauri::AppHandle, state: &MobileState) -> MobileResult<DepotClient> {
    let mut cached = state.client.lock().map_err(|_| {
        MobileError::new(
            MobileErrorCode::Internal,
            "the Depot client lock is poisoned",
        )
    })?;
    if let Some(client) = cached.as_ref() {
        return Ok(client.clone());
    }
    let not_linked = || MobileError::new(MobileErrorCode::NotLinked, "no Depot is linked");
    let link = read_link(app)?.ok_or_else(not_linked)?;
    let key = keystore::load_key()?.ok_or_else(not_linked)?;
    let client = DepotClient::new(&link.url, &key, link.fingerprint.as_deref())?;
    *cached = Some(client.clone());
    Ok(client)
}

#[tauri::command]
async fn get_status(
    app: tauri::AppHandle,
    state: State<'_, MobileState>,
) -> MobileResult<MobileStatus> {
    let client = match client(&app, &state) {
        Ok(client) => client,
        Err(error) if error.code == MobileErrorCode::NotLinked => {
            return Ok(MobileStatus {
                is_linked: false,
                depot_name: None,
                display_name: None,
            });
        }
        Err(error) => return Err(error),
    };
    let me = client.me().await?;
    Ok(MobileStatus {
        is_linked: true,
        depot_name: Some(me.depot_name),
        display_name: Some(me.display_name),
    })
}

/// Links with a `patina://depot/link` URL, from a QR code or pasted.
/// The key is checked with the Depot before anything is saved.
#[tauri::command]
async fn link_depot(
    app: tauri::AppHandle,
    state: State<'_, MobileState>,
    link: String,
) -> MobileResult<MobileStatus> {
    let parsed = patina_depot_link::parse_link(&link)?;
    let client = DepotClient::new(&parsed.url, &parsed.key, parsed.fingerprint.as_deref())?;
    let me = client.me().await?;
    keystore::save_key(&parsed.key)?;
    write_link(
        &app,
        &SavedLink {
            url: parsed.url,
            fingerprint: parsed.fingerprint,
        },
    )?;
    if let Ok(mut cached) = state.client.lock() {
        *cached = Some(client);
    }
    Ok(MobileStatus {
        is_linked: true,
        depot_name: Some(me.depot_name),
        display_name: Some(me.display_name),
    })
}

#[tauri::command]
async fn unlink_depot(app: tauri::AppHandle, state: State<'_, MobileState>) -> MobileResult<()> {
    keystore::delete_key()?;
    match std::fs::remove_file(link_path(&app)?) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
        _ => {}
    }
    if let Ok(mut cached) = state.client.lock() {
        *cached = None;
    }
    Ok(())
}

#[tauri::command]
async fn list_games(
    app: tauri::AppHandle,
    state: State<'_, MobileState>,
) -> MobileResult<Vec<DepotGame>> {
    client(&app, &state)?.games().await
}

#[tauri::command]
async fn list_devices(
    app: tauri::AppHandle,
    state: State<'_, MobileState>,
) -> MobileResult<Vec<Device>> {
    client(&app, &state)?.devices().await
}

#[tauri::command]
async fn wake_device(
    app: tauri::AppHandle,
    state: State<'_, MobileState>,
    key_id: i64,
) -> MobileResult<()> {
    client(&app, &state)?.wake_device(key_id).await
}

#[tauri::command]
async fn list_remote_installs(
    app: tauri::AppHandle,
    state: State<'_, MobileState>,
) -> MobileResult<Vec<RemoteInstall>> {
    client(&app, &state)?.remote_installs().await
}

#[tauri::command]
async fn queue_remote_install(
    app: tauri::AppHandle,
    state: State<'_, MobileState>,
    request: NewRemoteInstall,
) -> MobileResult<RemoteInstall> {
    client(&app, &state)?.create_remote_install(&request).await
}

#[tauri::command]
async fn cancel_remote_install(
    app: tauri::AppHandle,
    state: State<'_, MobileState>,
    install_id: i64,
) -> MobileResult<()> {
    client(&app, &state)?
        .cancel_remote_install(install_id)
        .await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().manage(MobileState::default());
    #[cfg(mobile)]
    let builder = builder.plugin(tauri_plugin_barcode_scanner::init());
    let result = builder
        .invoke_handler(tauri::generate_handler![
            get_status,
            link_depot,
            unlink_depot,
            list_games,
            list_devices,
            wake_device,
            list_remote_installs,
            queue_remote_install,
            cancel_remote_install,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = result {
        tracing::error!(%error, "Patina could not start");
        std::process::exit(1);
    }
}
