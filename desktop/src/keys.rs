//! Hotkey strings ("Ctrl + Shift + D") <-> Windows virtual-key codes.
//! Port of ipc/KeyToCode.ts: its codes already are Windows VK codes.

pub const KEYS: &[(&str, u16)] = &[
    ("Backspace", 8), ("Tab", 9), ("Enter", 13), ("Shift", 16), ("Ctrl", 17), ("Alt", 18),
    ("CapsLock", 20), ("Escape", 27), ("Space", 32), ("PageUp", 33), ("PageDown", 34),
    ("End", 35), ("Home", 36), ("ArrowLeft", 37), ("ArrowUp", 38), ("ArrowRight", 39),
    ("ArrowDown", 40), ("Insert", 45), ("Delete", 46),
    ("0", 48), ("1", 49), ("2", 50), ("3", 51), ("4", 52), ("5", 53), ("6", 54), ("7", 55),
    ("8", 56), ("9", 57),
    ("A", 65), ("B", 66), ("C", 67), ("D", 68), ("E", 69), ("F", 70), ("G", 71), ("H", 72),
    ("I", 73), ("J", 74), ("K", 75), ("L", 76), ("M", 77), ("N", 78), ("O", 79), ("P", 80),
    ("Q", 81), ("R", 82), ("S", 83), ("T", 84), ("U", 85), ("V", 86), ("W", 87), ("X", 88),
    ("Y", 89), ("Z", 90),
    ("Numpad0", 96), ("Numpad1", 97), ("Numpad2", 98), ("Numpad3", 99), ("Numpad4", 100),
    ("Numpad5", 101), ("Numpad6", 102), ("Numpad7", 103), ("Numpad8", 104), ("Numpad9", 105),
    ("NumpadMultiply", 106), ("NumpadAdd", 107), ("NumpadSubtract", 109),
    ("NumpadDecimal", 110), ("NumpadDivide", 111),
    ("F1", 112), ("F2", 113), ("F3", 114), ("F4", 115), ("F5", 116), ("F6", 117), ("F7", 118),
    ("F8", 119), ("F9", 120), ("F10", 121), ("F11", 122), ("F12", 123), ("F13", 124),
    ("F14", 125), ("F15", 126), ("F16", 127), ("F17", 128), ("F18", 129), ("F19", 130),
    ("F20", 131), ("F21", 132), ("F22", 133), ("F23", 134), ("F24", 135),
    ("Semicolon", 186), ("Equal", 187), ("Comma", 188), ("Minus", 189), ("Period", 190),
    ("Slash", 191), ("Backquote", 192), ("BracketLeft", 219), ("Backslash", 220),
    ("BracketRight", 221), ("Quote", 222),
];

pub fn vk(name: &str) -> Option<u16> {
    KEYS.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

pub fn name(vk: u16) -> Option<&'static str> {
    // generic modifier names for left/right variants (VK_LSHIFT.. VK_RMENU)
    let vk = match vk {
        160 | 161 => 16,
        162 | 163 => 17,
        164 | 165 => 18,
        v => v,
    };
    KEYS.iter().find(|(_, c)| *c == vk).map(|(n, _)| *n)
}

pub fn is_mod_key(key: &str) -> bool {
    matches!(key, "Ctrl" | "Shift" | "Alt")
}

pub fn hotkey_to_string(keys: &[&str], mut ctrl: bool, mut shift: bool, mut alt: bool) -> String {
    ctrl |= keys.contains(&"Ctrl");
    shift |= keys.contains(&"Shift");
    alt |= keys.contains(&"Alt");
    let keys: Vec<&str> = keys.iter().copied().filter(|k| !is_mod_key(k)).collect();
    let m = match (ctrl, shift, alt) {
        (true, true, true) => "Ctrl + Shift + Alt",
        (false, true, true) => "Shift + Alt",
        (true, true, false) => "Ctrl + Shift",
        (true, false, true) => "Ctrl + Alt",
        (false, false, true) => "Alt",
        (true, false, false) => "Ctrl",
        (false, true, false) => "Shift",
        _ => "",
    };
    let joined = keys.join(" + ");
    if !m.is_empty() && !keys.is_empty() {
        format!("{m} + {joined}")
    } else if joined.is_empty() {
        m.to_string()
    } else {
        joined
    }
}

pub fn merge_two_hotkeys(a: &str, b: &str) -> String {
    let mut keys: Vec<&str> = Vec::new();
    for k in a.split(" + ").chain(b.split(" + ")) {
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    hotkey_to_string(&keys, false, false, false)
}

/// Modifier flags (MOD_ALT=1, MOD_CONTROL=2, MOD_SHIFT=4) and main key for RegisterHotKey.
pub fn parse_hotkey(s: &str) -> Option<(u32, u16)> {
    let mut mods = 0;
    let mut main = None;
    for part in s.split(" + ") {
        match part {
            "Alt" => mods |= 1,
            "Ctrl" => mods |= 2,
            "Shift" => mods |= 4,
            k => main = Some(vk(k)?),
        }
    }
    Some((mods, main?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_like_the_ts_version() {
        assert_eq!(merge_two_hotkeys("Ctrl + C", "Alt"), "Ctrl + Alt + C");
        assert_eq!(merge_two_hotkeys("Ctrl + C", "Ctrl"), "Ctrl + C");
        assert_eq!(hotkey_to_string(&["Shift"], false, false, false), "Shift");
        assert_eq!(hotkey_to_string(&["D"], true, true, false), "Ctrl + Shift + D");
    }

    #[test]
    fn parses_hotkeys() {
        assert_eq!(parse_hotkey("Ctrl + Shift + D"), Some((6, 68)));
        assert_eq!(parse_hotkey("F5"), Some((0, 116)));
        assert_eq!(parse_hotkey("Shift + Space"), Some((4, 32)));
        assert_eq!(parse_hotkey("Ctrl"), None);
        assert_eq!(parse_hotkey("Ctrl + Nope"), None);
    }

    #[test]
    fn names_generic_modifiers() {
        assert_eq!(name(162), Some("Ctrl"));
        assert_eq!(name(68), Some("D"));
    }
}
