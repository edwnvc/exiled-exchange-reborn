#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bus;
mod clipboard;
mod core;
mod files;
mod keys;
mod server;
mod updater;
mod win;

use bus::Bus;
use std::sync::Arc;
use tauri::menu::MenuBuilder;
use tauri::tray::TrayIconBuilder;
use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() {
    // `npm run dev` in renderer/ serves the UI with hot reload and proxies to :8584
    let dev_url = std::env::var("VITE_DEV_SERVER_URL").ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            let handle = app.handle().clone();
            let version = app.package_info().version.to_string();
            let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
            let bus = Arc::new(Bus::new(tx.clone()));

            let resolver = handle.clone();
            let srv = server::Srv {
                bus: bus.clone(),
                http: reqwest::Client::builder().cookie_store(true).build()?,
                assets: Arc::new(move |path| {
                    resolver.asset_resolver().get(path.to_string()).map(|a| (a.bytes.to_vec(), a.mime_type))
                }),
                version: version.clone(),
            };
            let port = tauri::async_runtime::block_on(server::start(srv, if dev_url.is_some() { 8584 } else { 0 }))?;
            let page = dev_url.clone().unwrap_or(format!("http://127.0.0.1:{port}/index.html"));

            let window = WebviewWindowBuilder::new(app, "overlay", WebviewUrl::External(page.parse()?))
                .title("Exiled Exchange Reborn")
                .inner_size(800.0, 600.0)
                .transparent(true)
                .decorations(false)
                .shadow(false)
                .resizable(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .focused(false)
                // created visible so WebView2 renders; hidden right after via Win32
                .visible(true)
                // overlay is hidden/covered most of the time: stop Chromium from
                // throttling it, else it reacts slowly right after showing
                // (first three features are wry's defaults, which this replaces).
                // --disable-gpu: the game saturates the GPU and WebView2's frames queue behind it
                // (measured 0.3-0.6 s stalls); CPU drawing of this small UI holds a steady 60 fps
                .additional_browser_args(
                    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion \
                     --disable-background-timer-throttling --disable-renderer-backgrounding \
                     --disable-backgrounding-occluded-windows --disable-gpu",
                )
                .initialization_script("window.__EE2_HOST__ = 'tauri';")
                .on_new_window(|url, _| {
                    let _ = open::that(url.as_str());
                    tauri::webview::NewWindowResponse::Deny
                })
                .build()?;
            #[cfg(debug_assertions)]
            if dev_url.is_some() {
                window.open_devtools();
            }
            let overlay_hwnd = window.hwnd()?.0 as isize;
            win::set_click_through(overlay_hwnd, true);
            win::hide(overlay_hwnd);

            bus.log(format!("info Windows / v{version} (tauri), ui at http://127.0.0.1:{port}"));
            win::start_input_thread(tx);
            tauri::async_runtime::spawn(updater::watch(handle.clone(), bus.clone()));
            tauri::async_runtime::spawn(
                core::Core::new(bus, handle.clone(), window, overlay_hwnd, dev_url.is_some()).run(rx),
            );

            let menu = MenuBuilder::new(app)
                .text("settings", "Settings/League")
                .text("browser", "Open in Browser")
                .separator()
                .text("config", "Open config folder")
                .text("quit", "Quit")
                .build()?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().cloned().ok_or("no icon")?)
                .tooltip(format!("Exiled Exchange Reborn v{version}"))
                .menu(&menu)
                .on_menu_event(move |app, ev| match ev.id().as_ref() {
                    "settings" => {
                        let key = core::OVERLAY_KEY.lock().unwrap().clone();
                        let key = if key.is_empty() { "Shift + Space".into() } else { key };
                        std::thread::spawn(move || win::message_box(
                            "Settings",
                            &format!("Open Path of Exile 2 and press \"{key}\". Click on the button with cog icon there."),
                        ));
                    }
                    "browser" => {
                        let _ = open::that(format!("http://localhost:{port}"));
                    }
                    "config" => {
                        let _ = open::that(files::data_dir());
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Exiled Exchange Reborn");
}
