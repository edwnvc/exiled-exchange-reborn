//! Files on disk: app config, game config ini, Client.txt watcher, data writer.
//! Port of main/src/host-files/*.

use crate::bus::Bus;
use serde_json::Value;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::Arc;

/// Same folder as the Electron build (%APPDATA%\exiled-exchange-2\apt-data),
/// so existing settings carry over.
pub fn data_dir() -> PathBuf {
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
    appdata.join("exiled-exchange-2").join("apt-data")
}

pub fn uploads_dir() -> PathBuf {
    data_dir().join("uploads")
}

fn config_path(tmp: bool) -> PathBuf {
    data_dir().join(if tmp { "config.json.tmp" } else { "config.json" })
}

pub fn load_config() -> Option<String> {
    fs::read_to_string(config_path(false)).ok()
}

/// Once a temporary config was written, keep using the tmp file (ConfigStore.ts).
pub fn save_config(contents: &str, tmp: bool, using_tmp: &mut bool) -> std::io::Result<()> {
    *using_tmp |= tmp;
    fs::create_dir_all(data_dir())?;
    fs::write(config_path(*using_tmp), contents)
}

/// None when no candidate or more than one exists (utils.ts guessFileLocation).
fn guess(candidates: &[PathBuf]) -> Option<PathBuf> {
    let found: Vec<&PathBuf> = candidates.iter().filter(|p| p.exists()).collect();
    (found.len() == 1).then(|| found[0].clone())
}

pub fn game_config_candidates() -> Vec<PathBuf> {
    let profile = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    vec![profile.join(r"Documents\My Games\Path of Exile 2\poe2_production_Config.ini")]
}

pub fn client_log_candidates() -> Vec<PathBuf> {
    vec![
        PathBuf::from(r"C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2\logs\Client.txt"),
        PathBuf::from(r"C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2\logs\Client.txt"),
    ]
}

/// Reads `show_advanced_item_descriptions` from the game ini ("18" or "18 1").
pub fn read_show_mods_key(path: &str, bus: &Bus) -> Option<String> {
    let path = if path.is_empty() {
        match guess(&game_config_candidates()) {
            Some(p) => p,
            None => {
                bus.log("error [GameConfig] Failed to find game configuration file in the default location.");
                return None;
            }
        }
    } else {
        PathBuf::from(path)
    };
    let Ok(contents) = fs::read_to_string(&path) else {
        bus.log("error [GameConfig] Failed to read game configuration file.");
        return None;
    };
    let value = ini_value(&contents, "ACTION_KEYS", "show_advanced_item_descriptions")?;
    let parsed = parse_config_hotkey(&value);
    if parsed.is_none() {
        bus.log(format!("error [GameConfig] Failed to read key: {value}."));
    }
    parsed
}

fn ini_value(contents: &str, section: &str, key: &str) -> Option<String> {
    let mut in_section = false;
    for line in contents.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.starts_with('[') {
            in_section = line == format!("[{section}]");
        } else if in_section {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == key {
                    return Some(v.trim().to_string());
                }
            }
        }
    }
    None
}

fn parse_config_hotkey(value: &str) -> Option<String> {
    let mut parts = value.split(' ');
    let main = crate::keys::name(parts.next()?.parse().ok()?)?;
    let (ctrl, shift, alt) = match parts.next() {
        None => (false, false, false),
        Some("1") => (false, true, false),
        Some("2") => (true, false, false),
        Some("3") => (false, false, true),
        Some(_) => return None,
    };
    Some(crate::keys::hotkey_to_string(&[main], ctrl, shift, alt))
}

/// Tails Client.txt; the core polls it every 450ms like fs.watchFile did.
pub struct LogWatcher {
    wanted: Option<String>,
    file: Option<(File, u64)>,
}

impl LogWatcher {
    pub fn new() -> Self {
        LogWatcher { wanted: None, file: None }
    }

    pub fn restart(&mut self, path: &str, enabled: bool, bus: &Bus) {
        if !enabled {
            bus.log("info [GameLogWatcher] disabled");
            self.file = None;
            self.wanted = None;
            return;
        }
        if self.wanted.as_deref() == Some(path) {
            return;
        }
        self.wanted = Some(path.to_string());
        self.file = None;

        let path = if path.is_empty() {
            let candidates = client_log_candidates();
            match guess(&candidates) {
                Some(p) => p,
                None if candidates.iter().filter(|p| p.exists()).count() > 1 => {
                    bus.log("error [GameLogWatcher] Found 2 log files, please enter one into settings:");
                    for p in &candidates {
                        bus.log(format!("\n {}", p.display()));
                    }
                    return;
                }
                None => {
                    bus.log("error [GameLogWatcher] No log file found");
                    return;
                }
            }
        } else {
            PathBuf::from(path)
        };
        match File::open(&path).and_then(|f| Ok((f.metadata()?.len(), f))) {
            Ok((len, f)) => self.file = Some((f, len)),
            Err(_) => bus.log("error [GameLogWatcher] Failed to watch file."),
        }
    }

    pub fn is_active(&self) -> bool {
        self.file.is_some()
    }

    pub fn rewind(&mut self) {
        if let Some((_, offset)) = &mut self.file {
            *offset = 0;
        }
    }

    /// New non-empty lines since the last call.
    pub fn read_new_lines(&mut self) -> Vec<String> {
        let Some((file, offset)) = &mut self.file else { return Vec::new() };
        let mut buf = Vec::new();
        if file.seek(SeekFrom::Start(*offset)).is_err() || file.read_to_end(&mut buf).is_err() {
            return Vec::new();
        }
        // only consume complete lines, a partial one is read on the next tick
        let end = buf.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        *offset += end as u64;
        String::from_utf8_lossy(&buf[..end])
            .split('\n')
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect()
    }
}

/// CLIENT->MAIN::write-data handler (FileWriter.ts).
pub struct DataWriter {
    enabled: bool,
    dir: PathBuf,
    item: Option<File>,
    client_log: Option<File>,
    last_ts: f64,
}

impl DataWriter {
    pub fn new() -> Self {
        DataWriter { enabled: false, dir: data_dir().join("csv-data"), item: None, client_log: None, last_ts: 0.0 }
    }

    pub fn restart(&mut self, enabled: bool, output: Option<&str>) {
        self.enabled = enabled;
        self.dir = match output {
            Some(p) if !p.is_empty() => PathBuf::from(p),
            _ => data_dir().join("csv-data"),
        };
    }

    pub fn flush_client_log(&mut self, bus: &Bus) {
        if self.client_log.take().is_some() {
            bus.log("info [FileWriter] Channel client-log closed.");
        }
    }

    pub fn handle(&mut self, e: &Value, bus: &Arc<Bus>) {
        if !self.enabled {
            return;
        }
        match e["action"].as_str() {
            Some("client-log-event") => {
                if self.client_log.is_none() {
                    let _ = fs::create_dir_all(&self.dir);
                    self.client_log = File::create(self.dir.join("client-log.ndjson")).ok();
                }
                let ts = e["data"]["ts"].as_f64().unwrap_or(0.0);
                if ts < self.last_ts {
                    bus.log(format!("warn [FileWriter] time just went backwards: {ts} < {}", self.last_ts));
                }
                self.last_ts = ts;
                write_line(&mut self.client_log, &e["data"].to_string(), "client-log", bus);
                if e["close"].as_bool() == Some(true) {
                    self.flush_client_log(bus);
                }
            }
            Some("log-item") => {
                write_line(&mut self.item, e["text"].as_str().unwrap_or_default(), "item", bus);
            }
            Some("session") if e["start"].as_bool() == Some(true) => {
                let (Some(name), Some(header)) = (e["name"].as_str(), e["header"].as_str()) else {
                    bus.log("error [FileWriter] Invalid session start event.");
                    return;
                };
                let path = self.dir.join(format!("{name}.csv"));
                let is_new = !path.exists();
                let file = fs::create_dir_all(&self.dir)
                    .and_then(|_| OpenOptions::new().create(true).append(true).open(&path));
                match file {
                    Ok(f) => {
                        self.item = Some(f);
                        if is_new {
                            write_line(&mut self.item, header, "item", bus);
                        }
                    }
                    Err(_) => bus.log("error [FileWriter] Failed to create session file."),
                }
            }
            Some("session") => {
                if self.item.take().is_some() {
                    bus.log("info [FileWriter] Channel item closed.");
                } else {
                    bus.log("error [FileWriter] Channel item already closed.");
                }
            }
            _ => {}
        }
    }
}

fn write_line(file: &mut Option<File>, line: &str, channel: &str, bus: &Bus) {
    match file {
        Some(f) => {
            let _ = writeln!(f, "{line}");
        }
        None => bus.log(format!("error [FileWriter] Unable to write to channel {channel}, channel closed.")),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_show_mods_key_from_ini() {
        let ini = "\u{feff}[DISPLAY]\nfoo=1\n[ACTION_KEYS]\nshow_advanced_item_descriptions=18\n";
        assert_eq!(ini_value(ini, "ACTION_KEYS", "show_advanced_item_descriptions").as_deref(), Some("18"));
        assert_eq!(parse_config_hotkey("18").as_deref(), Some("Alt"));
        assert_eq!(parse_config_hotkey("68 2").as_deref(), Some("Ctrl + D"));
        assert_eq!(parse_config_hotkey("68 9"), None);
    }
}
