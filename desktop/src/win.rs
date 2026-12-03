//! Win32 glue: global input hooks, hotkeys, foreground tracking, key injection,
//! window placement. Replaces uiohook-napi + electron-overlay-window.

use crate::bus::Ev;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use tokio::sync::mpsc::UnboundedSender;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

static TX: OnceLock<UnboundedSender<Ev>> = OnceLock::new();
static THREAD_ID: AtomicU32 = AtomicU32::new(0);
static GAME_HWND: AtomicIsize = AtomicIsize::new(0);
/// mouse move/down events are only forwarded while the core needs them
pub static WANT_MOUSE: AtomicBool = AtomicBool::new(false);
static HOTKEYS: Mutex<Vec<(i32, u32, u16)>> = Mutex::new(Vec::new());

const WM_SYNC_HOTKEYS: u32 = WM_APP + 1;

fn hwnd(h: isize) -> HWND {
    HWND(h as *mut _)
}

fn send(ev: Ev) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(ev);
    }
}

fn is_down(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000 != 0 }
}

/// Starts the thread that owns hooks + hotkeys and pumps their messages.
pub fn start_input_thread(tx: UnboundedSender<Ev>) {
    let _ = TX.set(tx);
    std::thread::spawn(|| unsafe {
        THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
        let module = GetModuleHandleW(None).ok();
        let _kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), module.map(Into::into), 0);
        let _ms = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module.map(Into::into), 0);
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(win_event_proc), 0, 0, flags);
        SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND, None, Some(win_event_proc), 0, 0, flags);
        SetWinEventHook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE, None, Some(win_event_proc), 0, 0, flags);

        let mut registered: Vec<i32> = Vec::new();
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            match msg.message {
                WM_HOTKEY => send(Ev::Hotkey(msg.wParam.0 as i32)),
                WM_SYNC_HOTKEYS => {
                    for id in registered.drain(..) {
                        let _ = UnregisterHotKey(None, id);
                    }
                    for (id, mods, vk) in HOTKEYS.lock().unwrap().iter().copied() {
                        let mods = HOT_KEY_MODIFIERS(mods) | MOD_NOREPEAT;
                        if RegisterHotKey(None, id, mods, vk as u32).is_ok() {
                            registered.push(id);
                        } else {
                            send(Ev::HotkeyFailed(id));
                        }
                    }
                }
                _ => {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    });
}

/// Replaces the registered hotkeys: (id, MOD_* flags, virtual key).
pub fn set_hotkeys(list: Vec<(i32, u32, u16)>) {
    *HOTKEYS.lock().unwrap() = list;
    let tid = THREAD_ID.load(Ordering::SeqCst);
    if tid != 0 {
        unsafe {
            let _ = PostThreadMessageW(tid, WM_SYNC_HOTKEYS, WPARAM(0), LPARAM(0));
        }
    }
}

pub fn set_game_hwnd(h: isize) {
    GAME_HWND.store(h, Ordering::Relaxed);
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let k = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        // ignore keys we inject ourselves (copy item, chat)
        if k.flags.0 & LLKHF_INJECTED.0 == 0 {
            let vk = k.vkCode as u16;
            let down = matches!(wparam.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            // async state does not include the key being processed yet
            let state = |generic: VIRTUAL_KEY, l: VIRTUAL_KEY, r: VIRTUAL_KEY| {
                let this = vk == generic.0 || vk == l.0 || vk == r.0;
                if this { down } else { is_down(generic) }
            };
            let ctrl = state(VK_CONTROL, VK_LCONTROL, VK_RCONTROL);
            let shift = state(VK_SHIFT, VK_LSHIFT, VK_RSHIFT);
            let alt = state(VK_MENU, VK_LMENU, VK_RMENU);
            if down {
                send(Ev::KeyDown { vk, ctrl, shift, alt });
            } else {
                send(Ev::KeyUp { vk, alt });
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let m = &*(lparam.0 as *const MSLLHOOKSTRUCT);
        let (x, y) = (m.pt.x, m.pt.y);
        match wparam.0 as u32 {
            WM_MOUSEMOVE if WANT_MOUSE.load(Ordering::Relaxed) => {
                send(Ev::MouseMove { x, y, ctrl: is_down(VK_CONTROL), alt: is_down(VK_MENU) })
            }
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN if WANT_MOUSE.load(Ordering::Relaxed) => {
                send(Ev::MouseDown { x, y })
            }
            WM_MOUSEWHEEL if is_down(VK_CONTROL) => {
                let delta = (m.mouseData >> 16) as u16 as i16;
                send(Ev::Wheel { x, y, delta })
            }
            _ => {}
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    h: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    let is_game = h.0 as isize == GAME_HWND.load(Ordering::Relaxed) && id_object == OBJID_WINDOW.0;
    if event == EVENT_SYSTEM_FOREGROUND || is_game {
        send(Ev::WindowsChanged);
    }
}

pub fn foreground() -> isize {
    unsafe { GetForegroundWindow().0 as isize }
}

pub fn window_title(h: isize) -> String {
    let mut buf = [0u16; 256];
    let n = unsafe { GetWindowTextW(hwnd(h), &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

pub fn find_window(title: &str) -> isize {
    let wide: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    unsafe {
        FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr()))
            .map(|h| h.0 as isize)
            .unwrap_or(0)
    }
}

pub fn is_window(h: isize) -> bool {
    h != 0 && unsafe { IsWindow(Some(hwnd(h))).as_bool() }
}

pub fn is_minimized(h: isize) -> bool {
    unsafe { IsIconic(hwnd(h)).as_bool() }
}

/// Client area in physical screen pixels: (x, y, width, height).
pub fn client_rect(h: isize) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let mut r = RECT::default();
        GetClientRect(hwnd(h), &mut r).ok()?;
        let mut p = POINT::default();
        ClientToScreen(hwnd(h), &mut p).ok().ok()?;
        Some((p.x, p.y, r.right - r.left, r.bottom - r.top))
    }
}

pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

/// Brings a window to the foreground even when another process owns it.
pub fn focus(h: isize) {
    unsafe {
        let fg = GetForegroundWindow();
        let fg_thread = GetWindowThreadProcessId(fg, None);
        let me = GetCurrentThreadId();
        let attach = fg_thread != 0 && fg_thread != me;
        if attach {
            let _ = AttachThreadInput(me, fg_thread, true);
        }
        let _ = SetForegroundWindow(hwnd(h));
        let _ = BringWindowToTop(hwnd(h));
        if attach {
            let _ = AttachThreadInput(me, fg_thread, false);
        }
    }
}

pub fn show_no_activate(h: isize) {
    unsafe {
        let _ = ShowWindow(hwnd(h), SW_SHOWNOACTIVATE);
        let _ = SetWindowPos(hwnd(h), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

pub fn hide(h: isize) {
    unsafe {
        let _ = ShowWindow(hwnd(h), SW_HIDE);
    }
}

/// Click-through on/off. Not via tauri's set_ignore_cursor_events: tao rewrites
/// the style with WS_VISIBLE and re-shows the overlay we hid with SW_HIDE.
pub fn set_click_through(h: isize, on: bool) {
    unsafe {
        let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED).0 as isize;
        let ex = GetWindowLongPtrW(hwnd(h), GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd(h), GWL_EXSTYLE, if on { ex | bits } else { ex & !bits });
    }
}

pub fn set_bounds(h: isize, (x, y, w, hgt): (i32, i32, i32, i32)) {
    unsafe {
        let _ = SetWindowPos(hwnd(h), Some(HWND_TOPMOST), x, y, w, hgt, SWP_NOACTIVATE);
    }
}

pub fn message_box(title: &str, text: &str) {
    let t: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
    let m: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        MessageBoxW(None, PCWSTR(m.as_ptr()), PCWSTR(t.as_ptr()), MB_OK | MB_ICONINFORMATION);
    }
}

fn key_input(vk: u16, up: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
    let mut flags = KEYBD_EVENT_FLAGS(0);
    // arrows, Home/End, PageUp/Down, Insert/Delete, NumpadDivide need the extended flag
    if matches!(vk, 33..=40 | 45 | 46 | 111 | 163 | 165) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: VIRTUAL_KEY(vk), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 },
        },
    }
}

/// Presses (`up=false`) or releases keys, in order.
pub fn keys(list: &[u16], up: bool) {
    let inputs: Vec<INPUT> = list.iter().map(|&vk| key_input(vk, up)).collect();
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Taps `vk` while holding `mods`.
pub fn tap(vk: u16, mods: &[u16]) {
    let mut inputs: Vec<INPUT> = mods.iter().map(|&m| key_input(m, false)).collect();
    inputs.push(key_input(vk, false));
    inputs.push(key_input(vk, true));
    inputs.extend(mods.iter().rev().map(|&m| key_input(m, true)));
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}
