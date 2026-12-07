//! Win32 tray message pump and synchronization events.

use std::io;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    CreateEventW, EVENT_MODIFY_STATE, OpenEventW, ResetEvent, SetEvent, WaitForSingleObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, MB_ICONERROR, MSG, MessageBoxW, SetTimer,
    TranslateMessage,
};

use crate::single_instance;

const RELOAD_EVENT_NAME: &str = "Local\\OpenWisprConfigReload";

pub fn signal_config_reload() {
    let wide: Vec<u16> = RELOAD_EVENT_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let handle = OpenEventW(EVENT_MODIFY_STATE, 0, wide.as_ptr());
        if !handle.is_null() {
            SetEvent(handle);
            CloseHandle(handle);
        }
    }
}

fn create_reload_event() -> HANDLE {
    let wide: Vec<u16> = RELOAD_EVENT_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe { CreateEventW(std::ptr::null(), 1, 0, wide.as_ptr()) }
}

pub fn report_startup_error(message: &str) {
    let message: Vec<u16> = message.encode_utf16().chain([0]).collect();
    let title: Vec<u16> = "OpenWispr".encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_ICONERROR,
        );
    }
}

pub struct Signals {
    reload: HANDLE,
    show_settings: HANDLE,
    model_ready: HANDLE,
}

impl Signals {
    pub fn new() -> Self {
        Self {
            reload: create_reload_event(),
            show_settings: single_instance::create_show_settings_event(),
            model_ready: single_instance::create_model_ready_event(),
        }
    }

    pub fn take_reload(&self) -> bool {
        take_event(self.reload)
    }

    pub fn take_show_settings(&self) -> bool {
        take_event(self.show_settings)
    }

    pub fn set_model_ready(&self, ready: bool) {
        single_instance::set_model_ready_flag(self.model_ready, ready);
    }
}

impl Drop for Signals {
    fn drop(&mut self) {
        for handle in [self.reload, self.show_settings, self.model_ready] {
            if !handle.is_null() {
                unsafe { CloseHandle(handle) };
            }
        }
    }
}

fn take_event(handle: HANDLE) -> bool {
    if !handle.is_null() && unsafe { WaitForSingleObject(handle, 0) } == WAIT_OBJECT_0 {
        unsafe { ResetEvent(handle) };
        true
    } else {
        false
    }
}

pub fn run<F: FnMut() -> bool>(init: impl FnOnce() -> Option<F>) -> io::Result<()> {
    let timer = unsafe { SetTimer(std::ptr::null_mut(), 1, 50, None) };
    if timer == 0 {
        return Err(io::Error::last_os_error());
    }

    let result = if let Some(mut tick) = init() {
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        loop {
            match unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } {
                -1 => break Err(io::Error::last_os_error()),
                0 => break Ok(()),
                _ => unsafe {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                },
            }
            if !tick() {
                break Ok(());
            }
        }
    } else {
        Ok(())
    };

    unsafe { KillTimer(std::ptr::null_mut(), timer) };
    result
}
