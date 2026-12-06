//! Windows-specific global hotkey hook (`WH_KEYBOARD_LL`), `SendInput` paste/typing, and beeps.

use arboard::Clipboard;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{OnceLock, mpsc};
use std::time::Duration;
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Diagnostics::Debug::Beep;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput,
    VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RETURN,
    VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HHOOK, KBDLLHOOKSTRUCT, MSG, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
    WM_SYSKEYUP,
};

pub const MOD_CTRL: u8 = 1 << 0;
pub const MOD_WIN: u8 = 1 << 1;
pub const MOD_ALT: u8 = 1 << 2;
pub const MOD_SHIFT: u8 = 1 << 3;

const VK_V: u16 = 0x56;

static MODS_HELD: AtomicU8 = AtomicU8::new(0);
static HOOK_TX: OnceLock<mpsc::Sender<u8>> = OnceLock::new();

pub fn mods_mask(mods: &[String]) -> u8 {
    let mut mask = 0_u8;
    for m in mods {
        match m.as_str() {
            "ctrl" => mask |= MOD_CTRL,
            "win" => mask |= MOD_WIN,
            "alt" => mask |= MOD_ALT,
            "shift" => mask |= MOD_SHIFT,
            _ => {}
        }
    }
    if mask == 0 {
        MOD_CTRL | MOD_WIN
    } else {
        mask
    }
}

pub fn beep(freq: u32, dur_ms: u32) {
    unsafe {
        let _ = Beep(freq, dur_ms);
    }
}

fn vk_to_mod_bit(vk: u16) -> u8 {
    match vk {
        x if x == VK_CONTROL || x == VK_LCONTROL || x == VK_RCONTROL => MOD_CTRL,
        x if x == VK_LWIN || x == VK_RWIN => MOD_WIN,
        x if x == VK_MENU || x == VK_LMENU || x == VK_RMENU => MOD_ALT,
        x if x == VK_SHIFT || x == VK_LSHIFT || x == VK_RSHIFT => MOD_SHIFT,
        _ => 0,
    }
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam != 0 {
        let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        let bit = vk_to_mod_bit(kb.vkCode as u16);
        if bit != 0 {
            let msg = wparam as u32;
            let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;

            if is_down {
                let prev = MODS_HELD.fetch_or(bit, Ordering::SeqCst);
                let next = prev | bit;
                if next != prev
                    && let Some(tx) = HOOK_TX.get()
                {
                    let _ = tx.send(next);
                }
            } else if is_up {
                let prev = MODS_HELD.fetch_and(!bit, Ordering::SeqCst);
                let next = prev & !bit;
                if next != prev
                    && let Some(tx) = HOOK_TX.get()
                {
                    let _ = tx.send(next);
                }
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut::<std::ffi::c_void>() as HHOOK, code, wparam, lparam) }
}

/// Start the Windows low-level keyboard hook and return a receiver of modifier bitmask updates.
pub fn start_modifier_listener() -> mpsc::Receiver<u8> {
    let (tx, rx) = mpsc::channel();
    let _ = HOOK_TX.set(tx);

    std::thread::Builder::new()
        .name("openwispr-hotkey".to_string())
        .spawn(move || unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), hinst, 0);
            if hook.is_null() {
                eprintln!("openwispr: SetWindowsHookExW failed");
                return;
            }
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            UnhookWindowsHookEx(hook);
        })
        .expect("spawn hotkey hook thread");

    rx
}

fn send_vk(vk: u16, key_up: bool) {
    let mut input: INPUT = unsafe { std::mem::zeroed() };
    input.r#type = INPUT_KEYBOARD;
    input.Anonymous = INPUT_0 {
        ki: KEYBDINPUT {
            wVk: vk,
            wScan: 0,
            dwFlags: if key_up { KEYEVENTF_KEYUP } else { 0 },
            time: 0,
            dwExtraInfo: 0,
        },
    };
    unsafe {
        SendInput(1, &input, std::mem::size_of::<INPUT>() as i32);
    }
}

fn send_unicode_unit(unit: u16) {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: 0,
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

pub fn insert_text(text: &str, paste_mode: bool, restore_clipboard: bool) {
    if text.is_empty() {
        return;
    }

    if paste_mode {
        let Ok(mut cb) = Clipboard::new() else {
            eprintln!("openwispr: clipboard unavailable");
            return;
        };
        let previous = if restore_clipboard {
            cb.get_text().ok()
        } else {
            None
        };

        if let Err(e) = cb.set_text(text.to_string()) {
            eprintln!("openwispr: clipboard set_text failed: {e}");
            return;
        }
        std::thread::sleep(Duration::from_millis(80));

        // Ensure Win/Alt/Shift modifiers from the hotkey aren't still held during Ctrl+V.
        for vk in [
            VK_LWIN, VK_RWIN, VK_MENU, VK_LMENU, VK_RMENU, VK_SHIFT, VK_LSHIFT, VK_RSHIFT,
        ] {
            send_vk(vk, true);
        }

        // Physical 'V' by virtual-key code works across Cyrillic & Latin layouts.
        send_vk(VK_CONTROL, false);
        send_vk(VK_V, false);
        send_vk(VK_V, true);
        send_vk(VK_CONTROL, true);

        std::thread::sleep(Duration::from_millis(150));

        if restore_clipboard && let Some(prev) = previous {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                if let Ok(mut cb) = Clipboard::new() {
                    let _ = cb.set_text(prev);
                }
            });
        }
    } else {
        for ch in text.chars() {
            if ch == '\n' {
                send_vk(VK_RETURN, false);
                send_vk(VK_RETURN, true);
            } else {
                let mut buf = [0_u16; 2];
                for unit in ch.encode_utf16(&mut buf) {
                    send_unicode_unit(*unit);
                }
            }
        }
    }
}
