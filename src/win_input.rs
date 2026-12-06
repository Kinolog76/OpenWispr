//! Windows-specific global hotkey hook (`WH_KEYBOARD_LL`), `SendInput` paste/typing, and beeps.

use arboard::Clipboard;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{OnceLock, mpsc};
use std::time::Duration;
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows_sys::Win32::System::Diagnostics::Debug::Beep;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput,
    VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RETURN,
    VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN,
    WM_SYSKEYUP,
};

pub const MOD_CTRL: u8 = 1 << 0;
pub const MOD_WIN: u8 = 1 << 1;
pub const MOD_ALT: u8 = 1 << 2;
pub const MOD_SHIFT: u8 = 1 << 3;

const VK_V: u16 = 0x56;

static MODS_HELD: AtomicU8 = AtomicU8::new(0);
static ON_MODIFIERS: OnceLock<Box<dyn Fn(u8) + Send + Sync>> = OnceLock::new();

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

fn modifier_key_bit(vk: u16) -> u8 {
    match vk {
        VK_CONTROL | VK_LCONTROL => 1 << 0,
        VK_RCONTROL => 1 << 1,
        VK_LWIN => 1 << 2,
        VK_RWIN => 1 << 3,
        VK_MENU | VK_LMENU => 1 << 4,
        VK_RMENU => 1 << 5,
        VK_SHIFT | VK_LSHIFT => 1 << 6,
        VK_RSHIFT => 1 << 7,
        _ => 0,
    }
}

fn modifier_mask(keys: u8) -> u8 {
    let mut mask = 0;
    for (index, bit) in [MOD_CTRL, MOD_WIN, MOD_ALT, MOD_SHIFT].into_iter().enumerate() {
        if keys & (0b11 << (2 * index)) != 0 {
            mask |= bit;
        }
    }
    mask
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && lparam != 0 {
        let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        let bit = modifier_key_bit(kb.vkCode as u16);
        if bit != 0 && kb.flags & LLKHF_INJECTED == 0 {
            let previous = MODS_HELD.load(Ordering::Relaxed);
            let current = match wparam as u32 {
                WM_KEYDOWN | WM_SYSKEYDOWN => previous | bit,
                WM_KEYUP | WM_SYSKEYUP => previous & !bit,
                _ => previous,
            };
            MODS_HELD.store(current, Ordering::Relaxed);
            let mask = modifier_mask(current);
            if mask != modifier_mask(previous) && let Some(callback) = ON_MODIFIERS.get() {
                callback(mask);
            }
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut::<std::ffi::c_void>() as HHOOK, code, wparam, lparam) }
}

/// Install the Windows low-level keyboard hook on a dedicated message loop.
pub fn start_modifier_listener(callback: impl Fn(u8) + Send + Sync + 'static) -> std::io::Result<()> {
    ON_MODIFIERS.set(Box::new(callback))
        .map_err(|_| std::io::Error::other("keyboard hook already initialized"))?;
    let (ready_tx, ready_rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("openwispr-hotkey".to_string())
        .spawn(move || unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), hinst, 0);
            if hook.is_null() {
                let _ = ready_tx.send(Err(std::io::Error::last_os_error()));
                return;
            }
            let _ = ready_tx.send(Ok(()));
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            UnhookWindowsHookEx(hook);
        })?;
    ready_rx.recv().map_err(std::io::Error::other)?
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
        let sequence = unsafe { GetClipboardSequenceNumber() };
        std::thread::sleep(Duration::from_millis(80));
        if sequence != unsafe { GetClipboardSequenceNumber() } {
            return;
        }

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

        if let Some(previous) = previous {
            std::thread::sleep(Duration::from_millis(450));
            if sequence != 0 && sequence == unsafe { GetClipboardSequenceNumber() } {
                let _ = cb.set_text(previous);
            }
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
