//! Global modifier chords and text insertion through macOS Quartz events.

use std::cell::Cell;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::thread;
use std::time::Duration;

use arboard::Clipboard;

use crate::i18n::Lang;

const SHIFT: u64 = 1 << 17;
const CONTROL: u64 = 1 << 18;
const OPTION: u64 = 1 << 19;
const COMMAND: u64 = 1 << 20;
const MODIFIERS: [(&str, u64); 4] = [
    ("ctrl", CONTROL),
    ("win", COMMAND),
    ("alt", OPTION),
    ("shift", SHIFT),
];
const FLAGS_CHANGED: u32 = 12;
const SESSION_EVENT_TAP: u32 = 1;
const HEAD_INSERT_EVENT_TAP: u32 = 0;
const LISTEN_ONLY: u32 = 1;
const HID_EVENT_TAP: u32 = 0;
const KEY_V: u16 = 9;
const KEY_RETURN: u16 = 36;

type NativeRef = *mut c_void;
type TapCallback = unsafe extern "C" fn(NativeRef, u32, NativeRef, NativeRef) -> NativeRef;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
    fn CGPreflightPostEventAccess() -> bool;
    fn CGRequestPostEventAccess() -> bool;
    fn CGEventTapCreate(
        location: u32,
        placement: u32,
        options: u32,
        events: u64,
        callback: TapCallback,
        user_info: NativeRef,
    ) -> NativeRef;
    fn CGEventTapEnable(tap: NativeRef, enable: bool);
    fn CGEventTapIsEnabled(tap: NativeRef) -> bool;
    fn CGEventGetFlags(event: NativeRef) -> u64;
    fn CGEventCreateKeyboardEvent(source: NativeRef, virtual_key: u16, down: bool) -> NativeRef;
    fn CGEventSetFlags(event: NativeRef, flags: u64);
    fn CGEventKeyboardSetUnicodeString(event: NativeRef, length: usize, text: *const u16);
    fn CGEventPost(location: u32, event: NativeRef);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopDefaultMode: NativeRef;
    fn CFRunLoopGetCurrent() -> NativeRef;
    fn CFMachPortCreateRunLoopSource(
        allocator: NativeRef,
        port: NativeRef,
        order: isize,
    ) -> NativeRef;
    fn CFMachPortIsValid(port: NativeRef) -> u8;
    fn CFRunLoopAddSource(run_loop: NativeRef, source: NativeRef, mode: NativeRef);
    fn CFRunLoopRemoveSource(run_loop: NativeRef, source: NativeRef, mode: NativeRef);
    fn CFRunLoopRunInMode(mode: NativeRef, seconds: f64, return_after_source: u8) -> i32;
    fn CFRelease(object: NativeRef);
}

#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    fn AudioServicesPlaySystemSound(sound: u32);
}

pub fn permissions_labels(lang: Lang) -> (&'static str, &'static str) {
    match lang {
        Lang::Ru => (
            "Разрешения клавиатуры…",
            "Для горячих клавиш разрешите «Мониторинг ввода», а для вставки текста — «Универсальный доступ».",
        ),
        Lang::Uk => (
            "Дозволи клавіатури…",
            "Для гарячих клавіш увімкніть «Моніторинг вводу», а для вставлення тексту — «Доступність».",
        ),
        _ => (
            "Keyboard Permissions…",
            "Allow Input Monitoring for hotkeys and Accessibility to insert text into other apps.",
        ),
    }
}

pub fn request_permissions() {
    unsafe {
        if !CGPreflightListenEventAccess() {
            CGRequestListenEventAccess();
        }
        if !CGPreflightPostEventAccess() {
            CGRequestPostEventAccess();
        }
    }
}

fn flags_to_mask(flags: u64) -> u8 {
    MODIFIERS
        .iter()
        .enumerate()
        .fold(0, |mask, (index, &(_, flag))| {
            mask | (u8::from(flags & flag != 0) << index)
        })
}

pub fn mods_mask(mods: &[String]) -> u8 {
    let flags = MODIFIERS
        .iter()
        .filter(|(name, _)| mods.iter().any(|value| value == name))
        .fold(0, |flags, (_, flag)| flags | flag);
    flags_to_mask(if flags == 0 { CONTROL | COMMAND } else { flags })
}

pub fn beep(_freq: u32, _duration_ms: u32) {
    unsafe { AudioServicesPlaySystemSound(0x1000) };
}

struct Listener {
    callback: Box<dyn Fn(u8) + Send + Sync>,
    held: Cell<u8>,
}

impl Listener {
    fn update(&self, mask: u8) {
        if self.held.replace(mask) != mask {
            (self.callback)(mask);
        }
    }
}

unsafe extern "C" fn flags_changed(
    _: NativeRef,
    kind: u32,
    event: NativeRef,
    info: NativeRef,
) -> NativeRef {
    if kind == FLAGS_CHANGED && !event.is_null() {
        // Quartz delivers this callback on the run loop that owns the listener.
        let listener = unsafe { &*info.cast::<Listener>() };
        listener.update(flags_to_mask(unsafe { CGEventGetFlags(event) }));
    }
    event
}

pub fn start_modifier_listener(
    callback: impl Fn(u8) + Send + Sync + 'static,
) -> std::io::Result<()> {
    thread::Builder::new()
        .name("openwispr-mac-hotkey".into())
        .spawn(move || {
            let listener = Listener {
                callback: Box::new(callback),
                held: Cell::new(0),
            };
            loop {
                if unsafe { CGPreflightListenEventAccess() } {
                    run_tap(&listener);
                    listener.update(0);
                }
                thread::sleep(Duration::from_secs(1));
            }
        })?;
    Ok(())
}

fn run_tap(listener: &Listener) {
    unsafe {
        let tap = CGEventTapCreate(
            SESSION_EVENT_TAP,
            HEAD_INSERT_EVENT_TAP,
            LISTEN_ONLY,
            1 << FLAGS_CHANGED,
            flags_changed,
            (listener as *const Listener).cast_mut().cast(),
        );
        if tap.is_null() {
            return;
        }
        let source = CFMachPortCreateRunLoopSource(null_mut(), tap, 0);
        if !source.is_null() {
            let run_loop = CFRunLoopGetCurrent();
            CFRunLoopAddSource(run_loop, source, kCFRunLoopDefaultMode);
            CGEventTapEnable(tap, true);
            while CFMachPortIsValid(tap) != 0 && CGPreflightListenEventAccess() {
                CFRunLoopRunInMode(kCFRunLoopDefaultMode, 1.0, 0);
                if !CGEventTapIsEnabled(tap) {
                    listener.update(0);
                    CGEventTapEnable(tap, true);
                }
            }
            CFRunLoopRemoveSource(run_loop, source, kCFRunLoopDefaultMode);
            CFRelease(source);
        }
        CFRelease(tap);
    }
}

fn send_key(key: u16, flags: u64, text: &[u16]) {
    for down in [true, false] {
        unsafe {
            let event = CGEventCreateKeyboardEvent(null_mut(), key, down);
            if event.is_null() {
                continue;
            }
            CGEventSetFlags(event, flags);
            if down && !text.is_empty() {
                CGEventKeyboardSetUnicodeString(event, text.len(), text.as_ptr());
            }
            CGEventPost(HID_EVENT_TAP, event);
            CFRelease(event);
        }
    }
}

pub fn insert_text(text: &str, paste_mode: bool, restore_clipboard: bool) {
    if text.is_empty() {
        return;
    }
    if !unsafe { CGPreflightPostEventAccess() } {
        eprintln!("openwispr: Accessibility permission is required to insert text");
        beep(0, 0);
        return;
    }
    if paste_mode {
        paste(text, restore_clipboard);
    } else {
        for ch in text.chars() {
            if ch == '\n' {
                send_key(KEY_RETURN, 0, &[]);
            } else {
                send_key(0, 0, ch.encode_utf16(&mut [0; 2]));
            }
        }
    }
}

fn paste(text: &str, restore: bool) {
    let Ok(mut clipboard) = Clipboard::new() else {
        eprintln!("openwispr: clipboard unavailable");
        return;
    };
    let previous = restore.then(|| clipboard.get_text().ok()).flatten();
    if let Err(error) = clipboard.set_text(text) {
        eprintln!("openwispr: could not write clipboard: {error}");
        return;
    }
    send_key(KEY_V, COMMAND, &[]);
    if let Some(previous) = previous {
        thread::sleep(Duration::from_millis(450));
        if clipboard.get_text().is_ok_and(|current| current == text) {
            let _ = clipboard.set_text(previous);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apple_modifier_flags_match_the_saved_chord() {
        let defaults = flags_to_mask(CONTROL | COMMAND);
        assert_eq!(mods_mask(&[]), defaults);
        assert_eq!(mods_mask(&["ctrl".into(), "win".into()]), defaults);
        assert_eq!(
            mods_mask(&["alt".into(), "shift".into()]),
            flags_to_mask(OPTION | SHIFT)
        );
        assert_eq!(flags_to_mask(COMMAND | (1 << 16)), flags_to_mask(COMMAND));
    }
}
