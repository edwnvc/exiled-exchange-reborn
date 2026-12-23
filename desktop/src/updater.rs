//! Looks for a newer GitHub release on startup and every few hours, and tells
//! the UI. Nothing is downloaded until the user clicks "Install now": that runs
//! the installer (passive mode) and exits; the installer starts the new
//! version. Signed with the key in tauri.conf.json `plugins.updater.pubkey`.

use crate::bus::Bus;
use crate::server::now_ms;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::AppHandle;
use tauri_plugin_updater::{Update, UpdaterExt};

const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// e.g. the app started with Windows, before the network was up
const RETRY_AFTER_ERROR: Duration = Duration::from_secs(10 * 60);

static RUNNING: AtomicBool = AtomicBool::new(false);
static FOUND: Mutex<Option<Update>> = Mutex::new(None);

pub async fn watch(app: AppHandle, bus: Arc<Bus>) {
    loop {
        let ok = check(&app, &bus, false).await;
        tokio::time::sleep(if ok { CHECK_EVERY } else { RETRY_AFTER_ERROR }).await;
    }
}

/// `by_user`: show progress and errors, which a background check keeps to the log.
pub async fn check(app: &AppHandle, bus: &Bus, by_user: bool) -> bool {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return true;
    }
    if by_user {
        bus.set_updater_state(json!({ "state": "checking-for-update" }));
    }
    let result = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(e) => Err(e),
    };
    let ok = result.is_ok();
    match result {
        Ok(Some(update)) => {
            bus.log(format!("info [Updater] found v{}", update.version));
            bus.set_updater_state(json!({ "state": "update-found", "version": update.version, "checkedAt": now_ms() }));
            *FOUND.lock().unwrap() = Some(update);
        }
        Ok(None) => bus.set_updater_state(json!({ "state": "update-not-available", "checkedAt": now_ms() })),
        Err(e) => {
            bus.log(format!("error [Updater] {e}"));
            if by_user {
                bus.set_updater_state(json!({ "state": "error", "checkedAt": now_ms() }));
            }
        }
    }
    RUNNING.store(false, Ordering::SeqCst);
    ok
}

pub async fn install(app: AppHandle, bus: Arc<Bus>) {
    let Some(update) = FOUND.lock().unwrap().clone() else { return };
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let version = update.version.clone();
    bus.log(format!("info [Updater] downloading v{version}"));
    bus.set_updater_state(json!({ "state": "update-available", "version": version, "noDownloadReason": null }));
    // Windows: starts the installer and exits this process
    match update.download_and_install(|_, _| {}, || {}).await {
        Ok(()) => app.restart(),
        Err(e) => {
            bus.log(format!("error [Updater] {e}"));
            // the UI then points to the downloads page
            bus.set_updater_state(json!({ "state": "update-available", "version": version, "noDownloadReason": "not-supported" }));
        }
    }
    RUNNING.store(false, Ordering::SeqCst);
}
