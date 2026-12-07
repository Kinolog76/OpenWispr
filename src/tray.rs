//! System tray icon, context menu, and main application loop.

use std::sync::{Arc, mpsc};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};
#[cfg(windows)]
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
#[cfg(windows)]
#[path = "tray_windows.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "macos/tray.rs"]
mod platform;

pub use platform::signal_config_reload;

use crate::audio::Recorder;
use crate::config::{self, Config};
use crate::i18n::{self, Lang};
use crate::input;
use crate::transcriber::WhisperEngine;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconState {
    Loading,
    Idle,
    Recording,
    Busy,
}

enum AppEvent {
    ModelLoaded(u64, Result<WhisperEngine, String>),
    TranscriptionFinished,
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
                set_px(
                    &mut rgba,
                    x,
                    y,
                    [color[0], color[1], color[2], (color[3] as f32 * aa) as u8],
                );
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
            #[cfg(target_os = "macos")]
            match m.as_str() {
                "ctrl" => return "Control".to_string(),
                "win" => return "Command".to_string(),
                "alt" => return "Option".to_string(),
                _ => {}
            }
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

fn open_settings_process() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--settings").spawn();
    }
}

pub fn run_tray_app() {
    if let Err(error) = platform::run(start_tray) {
        platform::report_startup_error(&error.to_string());
    }
}

fn start_tray() -> Option<impl FnMut() -> bool> {
    let mut cfg = config::load();
    let mut model = None;
    let mut load_generation = 0;
    let mut pending_transcriptions = 0;
    let recorder = match Recorder::new() {
        Ok(recorder) => recorder,
        Err(e) => {
            platform::report_startup_error(&format!("Could not start audio recording: {e}"));
            return None;
        }
    };

    let (ev_tx, ev_rx) = mpsc::channel::<AppEvent>();
    let (work_tx, work_rx) = mpsc::sync_channel::<(Arc<WhisperEngine>, Config, Vec<f32>)>(1);

    let icon_loading = make_icon([149, 165, 166, 255]);
    let icon_idle = make_icon([46, 204, 113, 255]);
    let icon_rec = make_icon([231, 76, 60, 255]);
    let icon_busy = make_icon([52, 152, 219, 255]);

    let initial_s = i18n::strings(Lang::resolve(&cfg.ui_language));

    let menu = Menu::new();
    let item_settings = MenuItem::new(initial_s.tray_settings, true, None);
    let item_status = MenuItem::new(initial_s.tray_loading, false, None);
    let item_quit = MenuItem::new(initial_s.tray_quit, true, None);
    let _ = menu.append(&item_settings);
    let _ = menu.append(&item_status);
    #[cfg(target_os = "macos")]
    let item_permissions = {
        let (title, _) = input::permissions_labels(Lang::resolve(&cfg.ui_language));
        let item = MenuItem::new(title, true, None);
        let _ = menu.append(&item);
        item
    };
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&item_quit);

    // Windows binds tray GUIDs for unsigned apps to the executable's path.
    // Our portable builds can be renamed, moved, or installed side by side.
    let tray = match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(cfg!(target_os = "macos"))
        .with_tooltip(initial_s.tray_loading)
        .with_icon(icon_loading.clone())
        .build()
    {
        Ok(tray) => tray,
        Err(e) => {
            platform::report_startup_error(&format!("Could not create the tray icon: {e}"));
            return None;
        }
    };

    let loader_tx = ev_tx.clone();
    let spawn_model_loader = move |generation, cfg: &Config| {
        let model_size = cfg.model_size.clone();
        let device = cfg.device.clone();
        let tx = loader_tx.clone();
        if let Err(e) = std::thread::Builder::new()
            .name("openwispr-loader".to_string())
            .spawn(move || {
                let result = WhisperEngine::load(&model_size, &device);
                let _ = tx.send(AppEvent::ModelLoaded(generation, result));
            })
        {
            let _ = loader_tx.send(AppEvent::ModelLoaded(generation, Err(e.to_string())));
        }
    };

    let worker_tx = ev_tx.clone();
    if let Err(e) = std::thread::Builder::new()
        .name("openwispr-worker".to_string())
        .spawn(move || {
            while let Ok((engine, cfg, audio)) = work_rx.recv() {
                if audio.len() >= crate::audio::SAMPLE_RATE as usize * 3 / 10 {
                    match engine.transcribe(&cfg, &audio) {
                        Ok(out) => {
                            input::insert_text(&out.text, cfg.paste_mode, cfg.restore_clipboard)
                        }
                        Err(e) => eprintln!("openwispr: transcription error: {e}"),
                    }
                }
                if worker_tx.send(AppEvent::TranscriptionFinished).is_err() {
                    break;
                }
            }
        })
    {
        platform::report_startup_error(&format!("Could not start the transcription worker: {e}"));
        return None;
    }

    let hotkey_tx = ev_tx.clone();
    if let Err(e) = input::start_modifier_listener(move |mask| {
        let _ = hotkey_tx.send(AppEvent::HotkeyMask(mask));
    }) {
        platform::report_startup_error(&format!("Could not register the keyboard hook: {e}"));
        return None;
    }

    let signals = platform::Signals::new();
    let mut combo_active = false;
    #[cfg(windows)]
    let tray_rx = TrayIconEvent::receiver();
    let menu_rx = MenuEvent::receiver();
    spawn_model_loader(load_generation, &cfg);
    let mut loading = true;

    Some(move || {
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

        #[cfg(windows)]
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
            }
            #[cfg(target_os = "macos")]
            if ev.id == item_permissions.id() {
                input::request_permissions();
            }
            if ev.id == item_quit.id() {
                let _ = tray.set_visible(false);
                return false;
            }
        }

        if signals.take_show_settings() {
            open_settings_process();
        }

        if signals.take_reload() {
            let new_cfg = config::load();
            let model_changed =
                cfg.model_size != new_cfg.model_size || cfg.device != new_cfg.device;
            if recorder.is_recording()
                && (model_changed
                    || cfg.push_to_talk != new_cfg.push_to_talk
                    || cfg.hotkey_mods != new_cfg.hotkey_mods)
            {
                let _ = recorder.stop();
            }
            cfg = new_cfg;
            let s = i18n::strings(Lang::resolve(&cfg.ui_language));
            item_settings.set_text(s.tray_settings);
            item_quit.set_text(s.tray_quit);
            #[cfg(target_os = "macos")]
            item_permissions.set_text(input::permissions_labels(Lang::resolve(&cfg.ui_language)).0);
            if model_changed || (model.is_none() && !loading) {
                model = None;
                load_generation += 1;
                signals.set_model_ready(false);
                item_status.set_text(s.tray_loading);
                apply_state(IconState::Loading, s.tray_loading.to_string());
                if !loading {
                    spawn_model_loader(load_generation, &cfg);
                    loading = true;
                }
            } else if model.is_some() {
                item_status.set_text(status_label(&cfg, true));
                if !recorder.is_recording() && pending_transcriptions == 0 {
                    apply_state(IconState::Idle, ready_title(&cfg));
                }
            }
        }

        while let Ok(ev) = ev_rx.try_recv() {
            match ev {
                AppEvent::ModelLoaded(generation, result) => {
                    if generation != load_generation {
                        spawn_model_loader(load_generation, &cfg);
                        continue;
                    }
                    loading = false;
                    let s = i18n::strings(Lang::resolve(&cfg.ui_language));
                    match result {
                        Ok(engine) => {
                            model = Some(Arc::new(engine));
                            signals.set_model_ready(true);
                            item_status.set_text(status_label(&cfg, true));
                            if pending_transcriptions == 0 {
                                apply_state(IconState::Idle, ready_title(&cfg));
                            } else {
                                apply_state(IconState::Busy, s.tray_processing.to_string());
                            }
                        }
                        Err(e) => {
                            eprintln!("openwispr: failed to load model: {e}");
                            item_status.set_text(s.tray_load_error);
                            apply_state(IconState::Loading, s.tray_load_error.to_string());
                        }
                    }
                }
                AppEvent::TranscriptionFinished => {
                    pending_transcriptions -= 1;
                    if model.is_some() && pending_transcriptions == 0 && !recorder.is_recording() {
                        apply_state(IconState::Idle, ready_title(&cfg));
                    }
                }
                AppEvent::HotkeyMask(held_mask) => {
                    let req = input::mods_mask(&cfg.hotkey_mods);
                    let active = (held_mask & req) == req;
                    if active == combo_active {
                        continue;
                    }
                    combo_active = active;

                    let Some(engine) = &model else {
                        if active {
                            input::beep(220, 120);
                        }
                        continue;
                    };

                    let s = i18n::strings(Lang::resolve(&cfg.ui_language));
                    let stop = if cfg.push_to_talk {
                        !active && recorder.is_recording()
                    } else {
                        active && recorder.is_recording()
                    };
                    if stop {
                        if let Some(audio) = recorder.stop() {
                            match work_tx.try_send((Arc::clone(engine), cfg.clone(), audio)) {
                                Ok(()) => pending_transcriptions += 1,
                                Err(e) => {
                                    eprintln!("openwispr: transcription queue unavailable: {e}");
                                    input::beep(220, 120);
                                }
                            }
                        }
                        if pending_transcriptions == 0 {
                            apply_state(IconState::Idle, ready_title(&cfg));
                        } else {
                            apply_state(IconState::Busy, s.tray_processing.to_string());
                        }
                    } else if active && pending_transcriptions < 2 {
                        if recorder.start(&cfg.input_device) {
                            apply_state(IconState::Recording, s.tray_recording.to_string());
                        } else {
                            input::beep(220, 120);
                        }
                    } else if active {
                        input::beep(220, 120);
                    }
                }
            }
        }
        true
    })
}
