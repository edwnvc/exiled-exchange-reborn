//! Clipboard + simulated keys: copy item text, paste in chat, stash search.
//! Port of shortcuts/HostClipboard.ts and text-box.ts. All functions block,
//! call them from spawn_blocking.

use crate::keys::vk;
use crate::win;
use arboard::Clipboard;
use std::thread::sleep;
use std::time::Duration;

const POLL_DELAY: u64 = 48;
const POLL_LIMIT: u64 = 500;
/// PoE must read the clipboard within this time, after that it is restored.
const RESTORE_AFTER: u64 = 120;

const ITEM_FIRST_LINES: &[(&str, &str)] = &[
    ("Item Class: ", "Rarity: "),
    ("Класс предмета: ", "Редкость: "),
    ("Classe d'objet: ", "Rareté: "),
    ("Gegenstandsklasse: ", "Seltenheit: "),
    ("Classe do Item: ", "Raridade: "),
    ("Clase de objeto: ", "Rareza: "),
    ("ชนิดไอเทม: ", "Rarity: "),
    ("아이템 종류: ", "아이템 희귀도: "),
    ("物品種類: ", "稀有度: "),
    ("物品类别: ", "Rarity: "),
    ("アイテムクラス: ", "レアリティ: "),
];

pub fn is_poe_item(text: &str) -> bool {
    ITEM_FIRST_LINES
        .iter()
        .any(|(a, b)| text.starts_with(a) || text.starts_with(b))
}

fn read(cb: &mut Clipboard) -> String {
    cb.get_text().unwrap_or_default()
}

/// Presses the game's copy keys and waits for item text on the clipboard.
/// `mods` are the modifiers to hold besides Ctrl+C (e.g. Alt for advanced mods).
pub fn copy_item_text(mods: &[u16], initial_delay: u64, restore: bool) -> Option<String> {
    let mut cb = Clipboard::new().ok()?;
    let mut before = read(&mut cb);
    if is_poe_item(&before) {
        before.clear();
        let _ = cb.clear();
    }

    win::keys(mods, false);
    win::tap(vk("C")?, &[]);
    // game was dropping key releases sent right away
    sleep(Duration::from_millis(10));
    let released: Vec<u16> = mods.iter().rev().copied().collect();
    win::keys(&released, true);

    sleep(Duration::from_millis(initial_delay.saturating_sub(10)));
    let mut elapsed = 0;
    loop {
        let after = read(&mut cb);
        if is_poe_item(&after) || elapsed >= POLL_LIMIT {
            if restore {
                let _ = cb.set_text(before);
            }
            return is_poe_item(&after).then_some(after);
        }
        elapsed += POLL_DELAY;
        sleep(Duration::from_millis(POLL_DELAY));
    }
}

/// Leaves `text` on the clipboard (e.g. the price, to paste in game).
pub fn set_text(text: &str) {
    if let Ok(mut cb) = Clipboard::new() {
        let _ = cb.set_text(text);
    }
}

/// Puts `text` on the clipboard, runs `keys`, restores the clipboard shortly after.
fn with_clipboard(text: &str, restore: bool, keys: impl FnOnce()) {
    let Ok(mut cb) = Clipboard::new() else { return };
    let saved = read(&mut cb);
    let _ = cb.set_text(text);
    keys();
    sleep(Duration::from_millis(RESTORE_AFTER));
    if restore {
        let _ = cb.set_text(saved);
    }
}

const CTRL: u16 = 17;
const ENTER: u16 = 13;
const HOME: u16 = 36;
const DELETE: u16 = 46;
const ARROW_UP: u16 = 38;
const ESCAPE: u16 = 27;

fn key(name: &str) -> u16 {
    vk(name).unwrap_or(0)
}

/// "@last" placeholder replies to the last whisper; other text replaces the chat input.
pub fn type_in_chat(text: &str, send: bool, restore: bool) {
    const LAST: &str = "@last";
    const AUTO_CLEAR: &[char] = &['#', '%', '@', '$', '&', '/'];

    let finish = || {
        win::tap(key("V"), &[CTRL]);
        if send {
            win::tap(ENTER, &[]);
            // restore the last chat
            win::tap(ENTER, &[]);
            win::tap(ARROW_UP, &[]);
            win::tap(ARROW_UP, &[]);
            win::tap(ESCAPE, &[]);
        }
    };

    if let Some(rest) = text.strip_prefix(LAST) {
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        with_clipboard(rest, restore, || {
            win::tap(ENTER, &[CTRL]);
            finish();
        });
    } else if let Some(rest) = text.strip_suffix(LAST) {
        with_clipboard(rest, restore, || {
            win::tap(ENTER, &[CTRL]);
            // pressed twice to focus the input when using a controller
            win::tap(HOME, &[]);
            win::tap(HOME, &[]);
            win::tap(DELETE, &[]);
            finish();
        });
    } else {
        with_clipboard(text, restore, || {
            win::tap(ENTER, &[]);
            if !text.starts_with(AUTO_CLEAR) {
                win::tap(key("A"), &[CTRL]);
            }
            finish();
        });
    }
}

pub fn stash_search(text: &str, restore: bool) {
    with_clipboard(text, restore, || {
        win::tap(key("F"), &[CTRL]);
        win::tap(key("V"), &[CTRL]);
        win::tap(ENTER, &[]);
    });
}

#[cfg(test)]
mod tests {
    use super::is_poe_item;

    #[test]
    fn detects_item_text() {
        assert!(is_poe_item("Item Class: Wands\nRarity: Rare"));
        assert!(is_poe_item("Rarity: Currency"));
        assert!(!is_poe_item("hello"));
    }
}
