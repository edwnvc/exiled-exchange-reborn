//! WebSocket clients (the overlay page, or a page opened in a normal browser)
//! and the event channel into the core. Port of main/src/server.ts event pipe
//! and RemoteLogger.ts.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use tokio::sync::mpsc::UnboundedSender;

/// Everything the core reacts to.
#[derive(Debug)]
pub enum Ev {
    /// IPC event from a client page: (name, payload)
    Client(String, Value),
    Hotkey(i32),
    KeyDown { vk: u16, ctrl: bool, shift: bool, alt: bool },
    KeyUp { vk: u16, alt: bool },
    MouseMove { x: i32, y: i32, ctrl: bool, alt: bool },
    MouseDown { x: i32, y: i32 },
    /// only sent while Ctrl is held
    Wheel { x: i32, y: i32, delta: i16 },
    HotkeyFailed(i32),
    /// foreground window changed or game window moved/resized
    WindowsChanged,
    /// item text read from clipboard after a copy-item hotkey
    ItemText { target: String, text: Option<String>, x: f64, y: f64, focus_overlay: bool },
    /// delayed timers fired by the core itself
    Timer(&'static str),
}

pub struct Bus {
    clients: Mutex<HashMap<u64, UnboundedSender<String>>>,
    last_active: Mutex<u64>,
    log_history: Mutex<String>,
    /// UpdateInfo shown in Settings > About
    updater: Mutex<Value>,
    pub core: UnboundedSender<Ev>,
}

impl Bus {
    pub fn new(core: UnboundedSender<Ev>) -> Self {
        Bus {
            clients: Mutex::default(),
            last_active: Mutex::new(0),
            log_history: Mutex::default(),
            updater: Mutex::new(json!({ "state": "initial" })),
            core,
        }
    }

    pub fn add_client(&self, id: u64, tx: UnboundedSender<String>) {
        self.clients.lock().unwrap().insert(id, tx);
        *self.last_active.lock().unwrap() = id;
        let history = self.log_history.lock().unwrap().clone();
        self.send_last_active("MAIN->CLIENT::log-entry", json!({ "message": history }));
    }

    pub fn remove_client(&self, id: u64) {
        let mut clients = self.clients.lock().unwrap();
        clients.remove(&id);
        if clients.len() == 1 {
            *self.last_active.lock().unwrap() = *clients.keys().next().unwrap();
            drop(clients);
            let _ = self.core.send(Ev::Client(
                "CLIENT->MAIN::used-recently".into(),
                json!({ "isOverlay": true }),
            ));
        }
    }

    pub fn mark_active(&self, id: u64) {
        *self.last_active.lock().unwrap() = id;
    }

    fn msg(name: &str, payload: Value) -> String {
        json!({ "name": name, "payload": payload }).to_string()
    }

    pub fn updater_state(&self) -> Value {
        self.updater.lock().unwrap().clone()
    }

    pub fn set_updater_state(&self, state: Value) {
        *self.updater.lock().unwrap() = state.clone();
        self.broadcast("MAIN->CLIENT::updater-state", state);
    }

    pub fn broadcast(&self, name: &str, payload: Value) {
        let msg = Self::msg(name, payload);
        for tx in self.clients.lock().unwrap().values() {
            let _ = tx.send(msg.clone());
        }
    }

    pub fn send_last_active(&self, name: &str, payload: Value) {
        let id = *self.last_active.lock().unwrap();
        if let Some(tx) = self.clients.lock().unwrap().get(&id) {
            let _ = tx.send(Self::msg(name, payload));
        }
    }

    /// Same format as RemoteLogger: "[time] level [Module] text\n"
    pub fn log(&self, message: impl AsRef<str>) {
        let line = format!("[{}] {}\n", local_time(), message.as_ref());
        eprint!("{line}");
        self.log_history.lock().unwrap().push_str(&line);
        self.broadcast("MAIN->CLIENT::log-entry", json!({ "message": line }));
    }
}

fn local_time() -> String {
    #[cfg(windows)]
    unsafe {
        let t = windows::Win32::System::SystemInformation::GetLocalTime();
        return format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond);
    }
    #[allow(unreachable_code)]
    String::new()
}
