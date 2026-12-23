//! Overlay state machine: game/overlay focus, visibility, hotkeys, widget area
//! tracking, host config. Port of OverlayWindow.ts, GameWindow.ts,
//! OverlayVisibility.ts, WidgetAreaTracker.ts, Shortcuts.ts and main.ts wiring.

use crate::bus::{Bus, Ev};
use crate::files::{self, DataWriter, LogWatcher};
use crate::keys::{self, is_mod_key, merge_two_hotkeys};
use crate::{clipboard, win};
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, WebviewWindow};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::task::JoinHandle;

/// Overlay key shown by the tray "Settings/League" item.
pub static OVERLAY_KEY: Mutex<String> = Mutex::new(String::new());

const ALT_KEYS: [u16; 3] = [18, 164, 165];

struct Action {
    shortcut: String,
    keep_mods: bool,
    action: Value,
}

struct Tracker {
    hold_key: String,
    close_threshold: f64,
    from: (f64, f64),
    area: (f64, f64, f64, f64),
}

pub struct Core {
    bus: Arc<Bus>,
    app: AppHandle,
    window: WebviewWindow,
    overlay_hwnd: isize,
    dev: bool,

    // host config
    configured: bool,
    actions: Vec<Action>,
    overlay_key: String,
    window_title: String,
    hide_on_blur: bool,
    stash_scroll: bool,
    log_keys: bool,
    restore_clipboard: bool,
    initial_delay: u64,
    show_mods_key: String,
    game_config_path: Option<String>,

    // state
    game_hwnd: isize,
    bounds: Option<(i32, i32, i32, i32)>,
    game_active: bool,
    interactive: bool,
    used_recently: bool,
    overlay_key_used: bool,
    should_show: bool,
    shown: bool,
    visible: bool,
    vis_timer: Option<JoinHandle<()>>,
    tracker: Option<Tracker>,
    hotkeys: Vec<(i32, u32, u16)>,
    copying: bool,
    /// price check timing: when the copy hotkey fired
    pc_started: Option<Instant>,
    restoring: bool,
    using_tmp_config: bool,
    log: LogWatcher,
    writer: DataWriter,
}

impl Core {
    pub fn new(bus: Arc<Bus>, app: AppHandle, window: WebviewWindow, overlay_hwnd: isize, dev: bool) -> Self {
        Core {
            bus,
            app,
            window,
            overlay_hwnd,
            dev,
            configured: false,
            actions: Vec::new(),
            overlay_key: "Shift + Space".into(),
            window_title: String::new(),
            hide_on_blur: false,
            stash_scroll: false,
            log_keys: false,
            restore_clipboard: false,
            initial_delay: 48,
            show_mods_key: "Alt".into(),
            game_config_path: None,
            game_hwnd: 0,
            bounds: None,
            game_active: false,
            interactive: false,
            used_recently: true,
            overlay_key_used: false,
            should_show: true,
            shown: false,
            visible: true,
            vis_timer: None,
            tracker: None,
            hotkeys: Vec::new(),
            copying: false,
            pc_started: None,
            restoring: false,
            using_tmp_config: false,
            log: LogWatcher::new(),
            writer: DataWriter::new(),
        }
    }

    pub async fn run(mut self, mut rx: UnboundedReceiver<Ev>) {
        let mut log_tick = tokio::time::interval(Duration::from_millis(450));
        loop {
            tokio::select! {
                ev = rx.recv() => match ev {
                    Some(ev) => self.handle(ev),
                    None => break,
                },
                _ = log_tick.tick() => self.read_game_log(),
            }
            win::WANT_MOUSE.store(
                self.tracker.is_some() || !self.visible || self.vis_timer.is_some(),
                Ordering::Relaxed,
            );
        }
    }

    fn handle(&mut self, ev: Ev) {
        match ev {
            Ev::Client(name, payload) => self.on_client(&name, payload),
            Ev::Hotkey(id) => self.on_hotkey(id),
            Ev::HotkeyFailed(id) => {
                let name = self.hotkey_name(id);
                self.bus.log(format!(
                    "error [Shortcuts] Failed to register a shortcut \"{name}\". It is already registered by another application."
                ));
            }
            Ev::KeyDown { vk, ctrl, shift, alt } => {
                let key = keys::name(vk).unwrap_or("not_supported_key");
                let pressed = if is_mod_key(key) { key.to_string() } else { keys::hotkey_to_string(&[key], ctrl, shift, alt) };
                if self.log_keys {
                    self.bus.log(format!("debug [Shortcuts] Keydown {pressed}"));
                }
                // overlay has focus: read its keys from the hook, a global
                // RegisterHotKey on Escape fails when another app holds it
                if self.interactive {
                    if pressed == "Escape" || pressed == "Ctrl + W" {
                        self.assert_game_active();
                    } else if pressed == self.overlay_key {
                        self.toggle_active_state();
                    }
                }
                if alt && !shift && !ctrl && ALT_KEYS.contains(&vk) {
                    self.make_invisible();
                } else {
                    self.make_visible();
                }
            }
            Ev::KeyUp { vk, alt } => {
                if self.log_keys {
                    self.bus.log(format!("debug [Shortcuts] Keyup {}", keys::name(vk).unwrap_or("not_supported_key")));
                }
                if !alt {
                    self.make_visible();
                }
            }
            Ev::MouseMove { x, y, ctrl, alt } => {
                if !alt {
                    self.make_visible();
                }
                self.track_mouse_move(x as f64, y as f64, ctrl, alt);
            }
            Ev::MouseDown { x, y } => {
                if let Some(t) = &self.tracker {
                    if inside((x as f64, y as f64), t.area) {
                        self.tracker = None;
                        self.assert_overlay_active();
                    }
                }
            }
            Ev::Wheel { x, y, delta } => {
                if self.stash_scroll && self.game_active && !self.is_stash_area(x, y) {
                    // wheel towards the user = next tab
                    let arrow = if delta < 0 { 39 } else { 37 };
                    win::tap(arrow, &[]);
                }
            }
            Ev::WindowsChanged => self.sync_game_window(),
            Ev::ItemText { target, text, x, y, focus_overlay } => {
                self.copying = false;
                match text {
                    Some(clipboard) => {
                        self.tracker = None;
                        self.log_pc_timing("item text");
                        self.bus.send_last_active(
                            "MAIN->CLIENT::item-text",
                            json!({ "target": target, "clipboard": clipboard, "position": { "x": x, "y": y }, "focusOverlay": focus_overlay }),
                        );
                        if focus_overlay && self.used_recently {
                            self.assert_overlay_active();
                        }
                    }
                    None => self.bus.log("warn [ClipboardPoller] No item text found."),
                }
            }
            Ev::Timer("invisible") => {
                self.vis_timer = None;
                self.visible = false;
                self.bus.broadcast("MAIN->OVERLAY::visibility", json!({ "isVisible": false }));
            }
            Ev::Timer("clipboard-restored") => self.restoring = false,
            Ev::Timer(_) => {}
        }
    }

    fn on_client(&mut self, name: &str, p: Value) {
        match name {
            "CLIENT->MAIN::update-host-config" => self.update_host_config(&p),
            "CLIENT->MAIN::save-config" => {
                let contents = p["contents"].as_str().unwrap_or_default();
                if !self.dev {
                    let tmp = p["isTemporary"].as_bool().unwrap_or(false);
                    if files::save_config(contents, tmp, &mut self.using_tmp_config).is_err() {
                        self.app.exit(1);
                    }
                }
                self.bus.broadcast("MAIN->CLIENT::config-changed", json!({ "contents": contents }));
            }
            "CLIENT->MAIN::used-recently" => self.used_recently = p["isOverlay"].as_bool().unwrap_or(false),
            "OVERLAY->MAIN::focus-game" => self.assert_game_active(),
            "OVERLAY->MAIN::price-check-painted" => self.log_pc_timing("painted"),
            "OVERLAY->MAIN::render-state" => {
                self.should_show = p["shouldShow"].as_bool().unwrap_or(true);
                self.sync_visibility();
            }
            "OVERLAY->MAIN::track-area" => {
                let dpr = p["dpr"].as_f64().unwrap_or(1.0);
                let f = |v: &Value| v.as_f64().unwrap_or(0.0) * dpr;
                // shortcut: DIP->physical via one dpr, mixed-DPI multi-monitor setups may be off
                self.tracker = Some(Tracker {
                    hold_key: p["holdKey"].as_str().unwrap_or_default().to_string(),
                    close_threshold: f(&p["closeThreshold"]),
                    from: (f(&p["from"]["x"]), f(&p["from"]["y"])),
                    area: (f(&p["area"]["x"]), f(&p["area"]["y"]), f(&p["area"]["width"]), f(&p["area"]["height"])),
                });
            }
            "CLIENT->MAIN::user-action" => match p["action"].as_str() {
                Some("quit") => self.app.exit(0),
                Some("stash-search") => self.stash_search(p["text"].as_str().unwrap_or_default().to_string()),
                Some("copy-text") => clipboard::set_text(p["text"].as_str().unwrap_or_default()),
                Some("check-for-update") => {
                    let (app, bus) = (self.app.clone(), self.bus.clone());
                    tauri::async_runtime::spawn(async move { crate::updater::check(&app, &bus, true).await });
                }
                Some("update-and-restart") => {
                    tauri::async_runtime::spawn(crate::updater::install(self.app.clone(), self.bus.clone()));
                }
                _ => {}
            },
            "CLIENT->MAIN::write-data" => self.writer.handle(&p, &self.bus),
            "CLIENT->MAIN::re-parse-log" => {
                if self.log.is_active() {
                    self.writer.flush_client_log(&self.bus);
                    self.log.rewind();
                    self.read_game_log();
                }
            }
            _ => {}
        }
    }

    fn update_host_config(&mut self, cfg: &Value) {
        let s = |k: &str| cfg[k].as_str().unwrap_or_default().to_string();
        let b = |k: &str| cfg[k].as_bool().unwrap_or(false);

        let game_config = s("gameConfig");
        if self.game_config_path.as_ref() != Some(&game_config) {
            self.show_mods_key = files::read_show_mods_key(&game_config, &self.bus).unwrap_or_else(|| "Alt".into());
            self.game_config_path = Some(game_config);
        }

        self.overlay_key = s("overlayKey");
        *OVERLAY_KEY.lock().unwrap() = self.overlay_key.clone();
        self.window_title = s("windowTitle");
        self.hide_on_blur = b("hideOverlayOnBlur");
        self.stash_scroll = b("stashScroll");
        self.log_keys = b("logKeys");
        self.restore_clipboard = b("restoreClipboard");
        self.initial_delay = cfg["initialDelay"].as_u64().unwrap_or(48);
        self.set_actions(cfg["shortcuts"].as_array().cloned().unwrap_or_default());
        self.log.restart(&s("clientLog"), b("readClientLog"), &self.bus);
        self.writer.restart(b("libraryAlpha"), cfg["libraryOutputPath"].as_str());

        self.configured = true;
        self.sync_game_window();
        self.sync_hotkeys();
    }

    /// Drops hotkeys reserved by the game and duplicates (Shortcuts.updateActions).
    fn set_actions(&mut self, list: Vec<Value>) {
        let copy_item = merge_two_hotkeys("Ctrl + C", &self.show_mods_key);
        let mut taken: Vec<String> = [
            "Ctrl + C", "Ctrl + V", "Ctrl + A", "Ctrl + F", "Ctrl + Enter", "Home", "Delete", "Enter",
            "ArrowUp", "ArrowRight", "ArrowLeft",
        ]
        .iter()
        .map(|s| s.to_string())
        .chain(Some(copy_item))
        .collect();

        let mut actions: Vec<Action> = Vec::new();
        let mut duplicates: Vec<String> = Vec::new();
        for v in list {
            let shortcut = v["shortcut"].as_str().unwrap_or_default().to_string();
            if taken.contains(&shortcut) {
                let reserved = !actions.iter().any(|a| a.shortcut == shortcut);
                self.bus.log(if reserved {
                    format!("error [Shortcuts] Hotkey \"{shortcut}\" reserved by the game will not be registered.")
                } else {
                    format!("error [Shortcuts] It is not possible to use the same hotkey \"{shortcut}\" for multiple actions.")
                });
                if reserved {
                    continue;
                }
                duplicates.push(shortcut.clone());
            } else {
                taken.push(shortcut.clone());
            }
            actions.push(Action { shortcut, keep_mods: v["keepModKeys"].as_bool().unwrap_or(false), action: v["action"].clone() });
        }
        actions.retain(|a| !duplicates.contains(&a.shortcut) || a.action["type"] == "toggle-overlay");
        self.actions = actions;
    }

    fn sync_hotkeys(&mut self) {
        let parse = |id: i32, s: &str| keys::parse_hotkey(s).map(|(m, k)| (id, m, k));
        let wanted: Vec<(i32, u32, u16)> = if self.game_active {
            self.actions.iter().enumerate().filter_map(|(i, a)| parse(i as i32, &a.shortcut)).collect()
        } else {
            Vec::new()
        };
        if wanted != self.hotkeys {
            self.hotkeys = wanted.clone();
            win::set_hotkeys(wanted);
        }
    }

    fn hotkey_name(&self, id: i32) -> String {
        self.actions.get(id as usize).map(|a| a.shortcut.clone()).unwrap_or_default()
    }

    fn on_hotkey(&mut self, id: i32) {
        let Some(entry) = self.actions.get(id as usize) else { return };
        let kind = entry.action["type"].as_str().unwrap_or_default().to_string();
        let action = entry.action.clone();
        let keep_mods = entry.keep_mods;
        let parts: Vec<&str> = entry.shortcut.split(" + ").collect();
        if self.log_keys {
            self.bus.log(format!("debug [Shortcuts] Action type: {kind}"));
        }

        // release the hotkey so it does not mix with the keys we send
        let release: Vec<u16> = parts
            .iter()
            .rev()
            .filter(|k| !keep_mods || !is_mod_key(k))
            .filter_map(|k| keys::vk(k))
            .collect();
        win::keys(&release, true);
        let held_mods: Vec<String> = if keep_mods {
            parts.iter().filter(|k| is_mod_key(k)).map(|k| k.to_string()).collect()
        } else {
            Vec::new()
        };

        let text = |k: &str| action[k].as_str().unwrap_or_default().to_string();
        match kind.as_str() {
            "toggle-overlay" => {
                self.tracker = None;
                self.toggle_active_state();
            }
            "paste-in-chat" => {
                if self.restoring {
                    return;
                }
                self.restoring = true;
                let (t, send, restore) = (text("text"), action["send"].as_bool().unwrap_or(false), self.restore_clipboard);
                let tx = self.bus.core.clone();
                tokio::task::spawn_blocking(move || {
                    clipboard::type_in_chat(&t, send, restore);
                    let _ = tx.send(Ev::Timer("clipboard-restored"));
                });
            }
            "trigger-event" => {
                self.bus.broadcast("MAIN->CLIENT::widget-action", json!({ "target": text("target") }));
            }
            "stash-search" => self.stash_search(text("text")),
            "copy-item" => {
                if self.copying {
                    return;
                }
                self.copying = true;
                self.pc_started = Some(Instant::now());
                let (px, py) = win::cursor_pos();
                let scale = self.window.scale_factor().unwrap_or(1.0);
                let mods: Vec<u16> = merge_two_hotkeys("Ctrl + C", &self.show_mods_key)
                    .split(" + ")
                    .filter(|k| *k != "C" && !held_mods.iter().any(|h| h == k))
                    .filter_map(keys::vk)
                    .collect();
                let (delay, restore, tx) = (self.initial_delay, self.restore_clipboard, self.bus.core.clone());
                let target = text("target");
                let focus_overlay = action["focusOverlay"].as_bool().unwrap_or(false);
                tokio::task::spawn_blocking(move || {
                    let text = clipboard::copy_item_text(&mods, delay, restore);
                    let _ = tx.send(Ev::ItemText { target, text, x: px as f64 / scale, y: py as f64 / scale, focus_overlay });
                });
            }
            // ocr-text: Heist gems OCR is PoE1 only, not ported
            _ => {}
        }
    }

    fn log_pc_timing(&self, step: &str) {
        if let (true, Some(t)) = (self.log_keys, self.pc_started) {
            self.bus.log(format!("debug [PriceCheck] {step} {} ms after hotkey", t.elapsed().as_millis()));
        }
    }

    fn stash_search(&mut self, text: String) {
        if self.restoring {
            return;
        }
        self.restoring = true;
        self.assert_game_active();
        let (restore, tx) = (self.restore_clipboard, self.bus.core.clone());
        tokio::task::spawn_blocking(move || {
            clipboard::stash_search(&text, restore);
            let _ = tx.send(Ev::Timer("clipboard-restored"));
        });
    }

    fn is_stash_area(&self, x: i32, y: i32) -> bool {
        let Some((bx, by, _, h)) = self.bounds else { return false };
        // sidebar is 370px wide at 800x600
        let sidebar = (h as f64 * 370.0 / 600.0).round() as i32;
        if x > bx + sidebar {
            return false;
        }
        let y = y as f64;
        y > by as f64 + h as f64 * 154.0 / 1600.0 && y < by as f64 + h as f64 * 1192.0 / 1600.0
    }

    fn track_mouse_move(&mut self, x: f64, y: f64, ctrl: bool, alt: bool) {
        let Some(t) = &self.tracker else { return };
        let modifier = if ctrl { "Ctrl" } else if alt { "Alt" } else { "" };
        if !self.interactive && modifier != t.hold_key {
            if (x - t.from.0).hypot(y - t.from.1) > t.close_threshold {
                self.bus.broadcast("MAIN->OVERLAY::hide-exclusive-widget", Value::Null);
                self.tracker = None;
            }
        } else if inside((x, y), t.area) {
            self.assert_overlay_active();
        } else if self.interactive {
            self.tracker = None;
            self.assert_game_active();
        }
    }

    fn make_visible(&mut self) {
        if let Some(timer) = self.vis_timer.take() {
            timer.abort();
        } else if !self.visible {
            self.visible = true;
            self.bus.broadcast("MAIN->OVERLAY::visibility", json!({ "isVisible": true }));
        }
    }

    fn make_invisible(&mut self) {
        if !self.visible || self.vis_timer.is_some() {
            return;
        }
        let delay = if self.interactive { 85 } else { 275 };
        let tx = self.bus.core.clone();
        self.vis_timer = Some(tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(delay)).await;
            let _ = tx.send(Ev::Timer("invisible"));
        }));
    }

    /// Follows the foreground window and the game window's position.
    fn sync_game_window(&mut self) {
        if !self.configured {
            return;
        }
        let fg = win::foreground();
        let fg_is_game = fg != 0 && fg != self.overlay_hwnd && win::window_title(fg) == self.window_title;
        if !win::is_window(self.game_hwnd) || (fg_is_game && fg != self.game_hwnd) {
            let found = if fg_is_game { fg } else { win::find_window(&self.window_title) };
            if found != self.game_hwnd {
                self.game_hwnd = found;
                self.bounds = None;
                win::set_game_hwnd(found);
                if found != 0 {
                    // shortcut: no check for PoE running as admin (input hooks then miss its keys)
                    self.bus.broadcast("MAIN->OVERLAY::overlay-attached", Value::Null);
                }
            }
        }
        if self.game_hwnd != 0 && !win::is_minimized(self.game_hwnd) {
            let rect = win::client_rect(self.game_hwnd);
            if rect.is_some() && rect != self.bounds {
                self.bounds = rect;
                win::set_bounds(self.overlay_hwnd, rect.unwrap());
            }
        }

        if !fg_is_game && fg != self.overlay_hwnd && self.interactive {
            // user switched to another app while the overlay had focus
            self.interactive = false;
            win::set_click_through(self.overlay_hwnd, true);
            // game_active was already false, so set_game_active won't tell the UI
            self.bus.broadcast(
                "MAIN->OVERLAY::focus-change",
                json!({ "game": false, "overlay": false, "usingHotkey": false }),
            );
        }
        self.set_game_active(fg_is_game);
        self.sync_visibility();
        self.sync_hotkeys();
    }

    fn set_game_active(&mut self, active: bool) {
        if self.game_active == active {
            return;
        }
        self.game_active = active;
        if active && self.interactive {
            self.interactive = false;
            win::set_click_through(self.overlay_hwnd, true);
        }
        self.bus.broadcast(
            "MAIN->OVERLAY::focus-change",
            json!({ "game": active, "overlay": self.interactive, "usingHotkey": self.overlay_key_used }),
        );
        self.overlay_key_used = false;
        self.sync_visibility();
        self.sync_hotkeys();
    }

    fn assert_overlay_active(&mut self) {
        if self.interactive {
            return;
        }
        self.interactive = true;
        win::set_click_through(self.overlay_hwnd, false);
        self.sync_visibility();
        win::focus(self.overlay_hwnd);
        self.set_game_active(false);
        self.sync_hotkeys();
    }

    /// No early return when not interactive: the UI asks for this (Esc,
    /// Cancel) and must hear back even if our focus state drifted.
    fn assert_game_active(&mut self) {
        self.interactive = false;
        win::set_click_through(self.overlay_hwnd, true);
        if self.game_hwnd != 0 {
            win::focus(self.game_hwnd);
        }
        if self.game_active {
            // set_game_active would skip the broadcast
            self.bus.broadcast(
                "MAIN->OVERLAY::focus-change",
                json!({ "game": true, "overlay": false, "usingHotkey": false }),
            );
        }
        self.set_game_active(true);
        self.sync_visibility();
        self.sync_hotkeys();
    }

    fn toggle_active_state(&mut self) {
        self.overlay_key_used = true;
        if self.interactive {
            self.assert_game_active();
        } else {
            self.assert_overlay_active();
        }
    }

    fn sync_visibility(&mut self) {
        let show = self.interactive || (self.game_active && (!self.hide_on_blur || self.should_show));
        if show && !self.shown {
            win::show_no_activate(self.overlay_hwnd);
        } else if !show && self.shown {
            win::hide(self.overlay_hwnd);
        }
        self.shown = show;
    }

    fn read_game_log(&mut self) {
        let lines = self.log.read_new_lines();
        if !lines.is_empty() {
            self.bus.broadcast("MAIN->CLIENT::game-log", json!({ "lines": lines }));
        }
    }
}

fn inside((x, y): (f64, f64), (rx, ry, w, h): (f64, f64, f64, f64)) -> bool {
    x > rx && x < rx + w && y > ry && y < ry + h
}
