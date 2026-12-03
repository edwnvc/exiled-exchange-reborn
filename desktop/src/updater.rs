//! "Check now" in Settings > About: finds the latest GitHub release, downloads
//! it, runs the installer (passive mode) and exits; the installer starts the
//! new version. Signed with the key in tauri.conf.json `plugins.updater.pubkey`.

use crate::bus::Bus;
use crate::server::now_ms;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

static RUNNING: AtomicBool = AtomicBool::new(false);

pub async fn update(app: AppHandle, bus: Arc<Bus>) {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    bus.set_updater_state(json!({ "state": "checking-for-update" }));
    if let Err(e) = check_and_install(&app, &bus).await {
        bus.log(format!("error [Updater] {e}"));
        bus.set_updater_state(json!({ "state": "error", "checkedAt": now_ms() }));
    }
    RUNNING.store(false, Ordering::SeqCst);
}

async fn check_and_install(app: &AppHandle, bus: &Bus) -> tauri_plugin_updater::Result<()> {
    let Some(update) = app.updater()?.check().await? else {
        bus.set_updater_state(json!({ "state": "update-not-available", "checkedAt": now_ms() }));
        return Ok(());
    };
    let version = update.version.clone();
    bus.log(format!("info [Updater] downloading v{version}"));
    bus.set_updater_state(json!({ "state": "update-available", "version": version, "noDownloadReason": null }));
    let bytes = update.download(|_, _| {}, || {}).await?;
    bus.set_updater_state(json!({ "state": "update-downloaded", "version": version }));
    // Windows: starts the installer and exits this process
    update.install(bytes)?;
    app.restart();
}
