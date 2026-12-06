//! Win32 named-mutex single-instance guards for the tray app and settings window.

use crate::config;
use crate::i18n::{self, Lang};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, OpenEventW, ResetEvent, SYNCHRONIZATION_SYNCHRONIZE,
    SetEvent, WaitForSingleObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, SW_RESTORE, SetForegroundWindow, ShowWindow,
};

const TRAY_MUTEX_NAME: &str = "Local\\OpenWisprSingleInstance";
const SETTINGS_MUTEX_NAME: &str = "Local\\OpenWisprSettingsWindow";
const SHOW_SETTINGS_EVENT_NAME: &str = "Local\\OpenWisprShowSettings";
const MODEL_READY_EVENT_NAME: &str = "Local\\OpenWisprModelReady";

pub struct InstanceGuard {
    handle: HANDLE,
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn try_acquire_mutex(name: &str) -> Option<InstanceGuard> {
    let wide = to_wide(name);
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
    if handle.is_null() {
        return None;
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            CloseHandle(handle);
        }
        return None;
    }
    Some(InstanceGuard { handle })
}

/// Ensure only one tray instance of OpenWispr runs at a time.
/// If another instance is already running, signals it to open Settings and returns `None`.
pub fn acquire_tray_instance() -> Option<InstanceGuard> {
    match try_acquire_mutex(TRAY_MUTEX_NAME) {
        Some(guard) => Some(guard),
        None => {
            signal_show_settings();
            None
        }
    }
}

/// Ensure only one Settings window is open at a time.
/// If already open, brings it to the foreground and returns `None`.
pub fn acquire_settings_instance() -> Option<InstanceGuard> {
    match try_acquire_mutex(SETTINGS_MUTEX_NAME) {
        Some(guard) => Some(guard),
        None => {
            focus_settings_window();
            None
        }
    }
}

pub fn create_show_settings_event() -> HANDLE {
    let wide = to_wide(SHOW_SETTINGS_EVENT_NAME);
    unsafe { CreateEventW(std::ptr::null(), 1, 0, wide.as_ptr()) }
}

pub fn signal_show_settings() {
    let wide = to_wide(SHOW_SETTINGS_EVENT_NAME);
    unsafe {
        let handle = OpenEventW(EVENT_MODIFY_STATE, 0, wide.as_ptr());
        if !handle.is_null() {
            SetEvent(handle);
            CloseHandle(handle);
        }
    }
    focus_settings_window();
}

pub fn focus_settings_window() {
    let cfg = config::load();
    let current_title = i18n::strings(Lang::resolve(&cfg.ui_language)).window_title;
    for candidate in [current_title, "OpenWispr — настройки", "OpenWispr — Settings"] {
        let title = to_wide(candidate);
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if !hwnd.is_null() {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
                return;
            }
        }
    }
}

pub fn create_model_ready_event() -> HANDLE {
    let wide = to_wide(MODEL_READY_EVENT_NAME);
    unsafe { CreateEventW(std::ptr::null(), 1, 0, wide.as_ptr()) }
}

pub fn set_model_ready_flag(handle: HANDLE, ready: bool) {
    if !handle.is_null() {
        unsafe {
            if ready {
                SetEvent(handle);
            } else {
                ResetEvent(handle);
            }
        }
    }
}

pub fn is_model_ready_flag() -> bool {
    let wide = to_wide(MODEL_READY_EVENT_NAME);
    unsafe {
        let handle = OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide.as_ptr());
        if handle.is_null() {
            return false;
        }
        let ready = WaitForSingleObject(handle, 0) == WAIT_OBJECT_0;
        CloseHandle(handle);
        ready
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_mutex_blocks_second_instance_until_dropped() {
        let name = "Local\\OpenWisprUnitTestMutex";
        let first = try_acquire_mutex(name);
        assert!(first.is_some());
        let second = try_acquire_mutex(name);
        assert!(second.is_none());
        drop(first);
        let third = try_acquire_mutex(name);
        assert!(third.is_some());
    }
}
