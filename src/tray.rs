//! System tray icon, context menu, and main application loop.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    CreateEventW, OpenEventW, ResetEvent, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, MSG, PostQuitMessage, SetTimer, TranslateMessage,
};

use crate::audio::Recorder;
use crate::config::{self, Config};
use crate::i18n::{self, Lang};
use crate::single_instance;
use crate::transcriber::WhisperEngine;
use crate::win_input;

const RELOAD_EVENT_NAME: &str = "Local\\OpenWisprConfigReload";
const TRAY_GUID: u128 = 0x8F2A1C7E_4B3D_4E9A_9C21_1A2B3C4D5E6F;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconState {
    Loading,
    Idle,
    Recording,
    Busy,
}

enum AppEvent {
    SetState(IconState, String),
    ModelReady(bool),
    RefreshMenu,
    HotkeyMask(u8),
}

fn make_icon(color: [u8; 4]) -> Icon {
    const SIZE: u32 = 64;
    let mut rgba = vec![0_u8; (SIZE * SIZE * 4) as usize];

    let set_px = |buf: &mut [u8], x: i32, y: i32, c: [u8; 4]| {
        if x < 0 || y < 0 || x >= SIZE as i32 || y >= SIZE as i32 {
            return;
        }
        let idx = ((y as u32 * SIZE + x as u32) * 4) as usize;
        // Simple alpha blend over existing pixel
        let sa = c[3] as f32 / 255.0;
        let da = buf[idx + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a > 0.0 {
            for ch in 0..3 {
                let src = c[ch] as f32;
                let dst = buf[idx + ch] as f32;
                buf[idx + ch] = ((src * sa + dst * da * (1.0 - sa)) / out_a).round() as u8;
            }
            buf[idx + 3] = (out_a * 255.0).round() as u8;
        }
    };

    // Circle (10..54) -> center (31.5, 31.5), radius 22.0
    let cx = 31.5_f32;
    let cy = 31.5_f32;
    let r = 22.0_f32;
    for y in 0..SIZE as i32 {
        for x in 0..SIZE as i32 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= r + 0.5 {
                let aa = (r + 0.5 - dist).clamp(0.0, 1.0);
                set_px(&mut rgba, x, y, [color[0], color[1], color[2], (color[3] as f32 * aa) as u8]);
            }
        }
    }

    // White microphone glyph inside the circle
    let white = [255_u8, 255, 255, 235];
    for y in 18..=42 {
        for x in 26..=38 {
            let rx = (x as f32 - 32.0).abs();
            let in_capsule = if y < 24 {
                let dy = 24.0 - y as f32;
                (rx * rx + dy * dy).sqrt() <= 6.0
            } else if y > 36 {
                let dy = y as f32 - 36.0;
                (rx * rx + dy * dy).sqrt() <= 6.0
            } else {
                true
            };
            if in_capsule {
                set_px(&mut rgba, x, y, white);
            }
        }
    }
    for y in 40..=52 {
        for x in 30..=34 {
            set_px(&mut rgba, x, y, white);
        }
    }

    Icon::from_rgba(rgba, SIZE, SIZE).expect("valid tray icon RGBA")
}

fn hotkey_label(cfg: &Config) -> String {
    cfg.hotkey_mods
        .iter()
        .map(|m| {
            let mut chars = m.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

fn ready_title(cfg: &Config) -> String {
    let s = i18n::strings(Lang::resolve(&cfg.ui_language));
    let verb = if cfg.push_to_talk {
        s.tray_ready_hold
    } else {
        s.tray_ready_tap
    };
    format!("OpenWispr — {verb} {})", hotkey_label(cfg))
}

fn status_label(cfg: &Config, model_ready: bool) -> String {
    let s = i18n::strings(Lang::resolve(&cfg.ui_language));
    if !model_ready {
        return s.tray_loading.to_string();
    }
    let verb = if cfg.push_to_talk {
        s.tray_menu_hold
    } else {
        s.tray_menu_tap
    };
    format!("{verb} {}", hotkey_label(cfg))
}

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

fn open_settings_process() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--settings").spawn();
    }
}

pub fn run_tray_app() {
    let cfg = Arc::new(Mutex::new(config::load()));
    let model: Arc<Mutex<Option<WhisperEngine>>> = Arc::new(Mutex::new(None));
    let model_ready = Arc::new(AtomicBool::new(false));
    let recorder = Arc::new(Recorder::new());

    let (ev_tx, ev_rx) = mpsc::channel::<AppEvent>();
    let work_queue: Arc<(Mutex<VecDeque<Option<Vec<f32>>>>, std::sync::Condvar)> =
        Arc::new((Mutex::new(VecDeque::new()), std::sync::Condvar::new()));

    let icon_loading = make_icon([149, 165, 166, 255]);
    let icon_idle = make_icon([46, 204, 113, 255]);
    let icon_rec = make_icon([231, 76, 60, 255]);
    let icon_busy = make_icon([52, 152, 219, 255]);

    let initial_cfg = cfg.lock().unwrap().clone();
    let initial_s = i18n::strings(Lang::resolve(&initial_cfg.ui_language));

    let menu = Menu::new();
    let item_settings = MenuItem::new(initial_s.tray_settings, true, None);
    let item_status = MenuItem::new(initial_s.tray_loading, false, None);
    let item_quit = MenuItem::new(initial_s.tray_quit, true, None);
    let _ = menu.append(&item_settings);
    let _ = menu.append(&item_status);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_quit);

    let tray = TrayIconBuilder::new()
        .with_guid(TRAY_GUID)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip(initial_s.tray_loading)
        .with_icon(icon_loading.clone())
        .build()
        .expect("failed to build tray icon");

    // Spawn model loader helper
    let spawn_model_loader = {
        let cfg = Arc::clone(&cfg);
        let model = Arc::clone(&model);
        let model_ready = Arc::clone(&model_ready);
        let ev_tx = ev_tx.clone();
        move || {
            let cfg_snap = cfg.lock().unwrap().clone();
            let model = Arc::clone(&model);
            let model_ready = Arc::clone(&model_ready);
            let ev_tx = ev_tx.clone();
            let s = i18n::strings(Lang::resolve(&cfg_snap.ui_language));
            model_ready.store(false, Ordering::SeqCst);
            let _ = ev_tx.send(AppEvent::ModelReady(false));
            let _ = ev_tx.send(AppEvent::SetState(
                IconState::Loading,
                s.tray_loading.to_string(),
            ));

            std::thread::Builder::new()
                .name("openwispr-loader".to_string())
                .spawn(move || {
                    match WhisperEngine::load(&cfg_snap.model_size, &cfg_snap.device) {
                        Ok(engine) => {
                            *model.lock().unwrap() = Some(engine);
                            model_ready.store(true, Ordering::SeqCst);
                            let _ = ev_tx.send(AppEvent::ModelReady(true));
                            let _ = ev_tx.send(AppEvent::SetState(
                                IconState::Idle,
                                ready_title(&cfg_snap),
                            ));
                            let _ = ev_tx.send(AppEvent::RefreshMenu);
                        }
                        Err(e) => {
                            eprintln!("openwispr: failed to load model: {e}");
                            let s = i18n::strings(Lang::resolve(&cfg_snap.ui_language));
                            let _ = ev_tx.send(AppEvent::SetState(
                                IconState::Loading,
                                s.tray_load_error.to_string(),
                            ));
                        }
                    }
                })
                .ok();
        }
    };

    // Initial model load
    spawn_model_loader();

    // Transcription worker thread
    {
        let cfg = Arc::clone(&cfg);
        let model = Arc::clone(&model);
        let recorder = Arc::clone(&recorder);
        let ev_tx = ev_tx.clone();
        let work_queue = Arc::clone(&work_queue);
        std::thread::Builder::new()
            .name("openwispr-worker".to_string())
            .spawn(move || {
                loop {
                    let item = {
                        let (lock, cvar) = &*work_queue;
                        let mut q = lock.lock().unwrap();
                        while q.is_empty() {
                            q = cvar.wait(q).unwrap();
                        }
                        q.pop_front().unwrap()
                    };
                    let Some(audio) = item else {
                        break;
                    };

                    if (audio.len() as f32 / crate::audio::SAMPLE_RATE as f32) >= 0.3 {
                        let cfg_snap = cfg.lock().unwrap().clone();
                        let res = {
                            let guard = model.lock().unwrap();
                            guard
                                .as_ref()
                                .map(|eng| eng.transcribe(&cfg_snap, &audio))
                        };
                        match res {
                            Some(Ok(out)) if !out.text.is_empty() => {
                                win_input::insert_text(
                                    &out.text,
                                    cfg_snap.paste_mode,
                                    cfg_snap.restore_clipboard,
                                );
                            }
                            Some(Err(e)) => {
                                eprintln!("openwispr: transcription error: {e}");
                            }
                            _ => {}
                        }
                    }

                    if !recorder.is_recording() {
                        let cfg_snap = cfg.lock().unwrap().clone();
                        let _ = ev_tx.send(AppEvent::SetState(
                            IconState::Idle,
                            ready_title(&cfg_snap),
                        ));
                    }
                }
            })
            .expect("spawn transcription worker");
    }

    // Global hotkey thread -> forwards into ev_tx
    {
        let hk_rx = win_input::start_modifier_listener();
        let ev_tx = ev_tx.clone();
        std::thread::Builder::new()
            .name("openwispr-hk-bridge".to_string())
            .spawn(move || {
                while let Ok(mask) = hk_rx.recv() {
                    let _ = ev_tx.send(AppEvent::HotkeyMask(mask));
                }
            })
            .expect("spawn hotkey bridge");
    }

    let reload_event = create_reload_event();
    let show_settings_event = single_instance::create_show_settings_event();
    let model_ready_event = single_instance::create_model_ready_event();
    let mut combo_active = false;
    let mut cur_ready = false;

    let tray_rx = TrayIconEvent::receiver();
    let menu_rx = MenuEvent::receiver();

    let timer_id = unsafe { SetTimer(std::ptr::null_mut(), 1, 50, None) };
    let mut msg: MSG = unsafe { std::mem::zeroed() };

    let apply_state = |state: IconState, title: String| {
        let icon = match state {
            IconState::Loading => &icon_loading,
            IconState::Idle => &icon_idle,
            IconState::Recording => &icon_rec,
            IconState::Busy => &icon_busy,
        };
        let _ = tray.set_icon(Some(icon.clone()));
        let _ = tray.set_tooltip(Some(title));
    };

    while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        while let Ok(ev) = tray_rx.try_recv() {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = ev
            {
                open_settings_process();
            }
        }

        while let Ok(ev) = menu_rx.try_recv() {
            if ev.id == item_settings.id() {
                open_settings_process();
            } else if ev.id == item_quit.id() {
                {
                    let (lock, cvar) = &*work_queue;
                    lock.lock().unwrap().push_back(None);
                    cvar.notify_all();
                }
                let _ = tray.set_visible(false);
                unsafe {
                    PostQuitMessage(0);
                }
            }
        }

        if !show_settings_event.is_null()
            && unsafe { WaitForSingleObject(show_settings_event, 0) } == WAIT_OBJECT_0
        {
            unsafe {
                ResetEvent(show_settings_event);
            }
            open_settings_process();
        }

        if !reload_event.is_null()
            && unsafe { WaitForSingleObject(reload_event, 0) } == WAIT_OBJECT_0
        {
            unsafe {
                ResetEvent(reload_event);
            }
            let new_cfg = config::load();
            let model_changed = {
                let mut guard = cfg.lock().unwrap();
                let changed =
                    guard.model_size != new_cfg.model_size || guard.device != new_cfg.device;
                *guard = new_cfg.clone();
                changed
            };
            let s = i18n::strings(Lang::resolve(&new_cfg.ui_language));
            item_settings.set_text(s.tray_settings);
            item_quit.set_text(s.tray_quit);
            item_status.set_text(status_label(&new_cfg, model_ready.load(Ordering::SeqCst)));
            if model_ready.load(Ordering::SeqCst) && !recorder.is_recording() {
                let _ = tray.set_tooltip(Some(ready_title(&new_cfg)));
            }
            if model_changed {
                spawn_model_loader();
            }
        }

        while let Ok(ev) = ev_rx.try_recv() {
            match ev {
                AppEvent::SetState(state, title) => apply_state(state, title),
                AppEvent::ModelReady(ready) => {
                    cur_ready = ready;
                    single_instance::set_model_ready_flag(model_ready_event, ready);
                    let c = cfg.lock().unwrap().clone();
                    item_status.set_text(status_label(&c, ready));
                }
                AppEvent::RefreshMenu => {
                    let c = cfg.lock().unwrap().clone();
                    item_status.set_text(status_label(&c, cur_ready));
                }
                AppEvent::HotkeyMask(held_mask) => {
                    let cfg_snap = cfg.lock().unwrap().clone();
                    let req = win_input::mods_mask(&cfg_snap.hotkey_mods);
                    let active = (held_mask & req) == req;
                    if active == combo_active {
                        continue;
                    }
                    combo_active = active;

                    if !model_ready.load(Ordering::SeqCst) {
                        if active {
                            win_input::beep(220, 120);
                        }
                        continue;
                    }

                    let s = i18n::strings(Lang::resolve(&cfg_snap.ui_language));
                    let stop_and_send = || {
                        if let Some(audio) = recorder.stop() {
                            apply_state(IconState::Busy, s.tray_processing.to_string());
                            let (lock, cvar) = &*work_queue;
                            lock.lock().unwrap().push_back(Some(audio));
                            cvar.notify_one();
                        } else {
                            apply_state(IconState::Idle, ready_title(&cfg_snap));
                        }
                    };

                    if cfg_snap.push_to_talk {
                        if active {
                            if recorder.start(&cfg_snap.input_device) {
                                apply_state(IconState::Recording, s.tray_recording.to_string());
                            }
                        } else {
                            stop_and_send();
                        }
                    } else if active {
                        if recorder.is_recording() {
                            stop_and_send();
                        } else if recorder.start(&cfg_snap.input_device) {
                            apply_state(IconState::Recording, s.tray_recording.to_string());
                        }
                    }
                }
            }
        }
    }

    if timer_id != 0 {
        unsafe {
            KillTimer(std::ptr::null_mut(), timer_id);
        }
    }
    for h in [reload_event, show_settings_event, model_ready_event] {
        if !h.is_null() {
            unsafe {
                CloseHandle(h);
            }
        }
    }
}
