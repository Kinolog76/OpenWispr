#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod config;
mod i18n;
mod settings_ui;
#[cfg_attr(target_os = "macos", path = "macos/single_instance.rs")]
mod single_instance;
mod textproc;
mod transcriber;
mod tray;
mod ui;
mod vad;
#[cfg_attr(target_os = "macos", path = "macos/input.rs")]
#[cfg_attr(windows, path = "win_input.rs")]
mod input;

use std::time::Duration;
#[cfg(windows)]
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
#[cfg(windows)]
use windows_sys::Win32::UI::HiDpi::{PROCESS_SYSTEM_DPI_AWARE, SetProcessDpiAwareness};

#[cfg(windows)]
fn enable_dpi_awareness() {
    unsafe {
        let _ = SetProcessDpiAwareness(PROCESS_SYSTEM_DPI_AWARE);
    }
}

#[cfg(windows)]
fn attach_parent_console() {
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn selftest(seconds: u64) -> Result<(), String> {
    #[cfg(windows)]
    attach_parent_console();
    let cfg = config::load();
    let input = if cfg.input_device.is_empty() {
        audio::default_input_device_name().ok_or("no default microphone is available")?
    } else {
        cfg.input_device.clone()
    };
    println!("Input: {input}");
    println!("Loading model '{}' (downloading if needed)...", cfg.model_size);

    let engine = transcriber::WhisperEngine::load(&cfg.model_size, &cfg.device)?;

    println!("\n>>> RECORDING {seconds}s - SPEAK NOW <<<\n");
    let rec = audio::Recorder::new().map_err(|err| err.to_string())?;
    if !rec.start(&cfg.input_device) {
        return Err("microphone did not open".to_string());
    }
    std::thread::sleep(Duration::from_secs(seconds));
    let pcm = rec.stop().ok_or("no audio captured")?;
    let res = engine.transcribe(&cfg, &pcm)?;
    println!("\n==== RESULT (lang={}) ====", res.detected_language);
    if res.text.is_empty() {
        println!("(nothing recognized)");
    } else {
        println!("{}", res.text);
    }
    Ok(())
}

fn main() {
    #[cfg(windows)]
    enable_dpi_awareness();
    let args: Vec<_> = std::env::args_os().collect();

    if args.iter().any(|a| a == "--selftest") {
        if let Err(err) = selftest(5) {
            eprintln!("ERROR: {err}");
            std::process::exit(1);
        }
    } else if args.iter().any(|a| a == "--settings") {
        if let Some(_guard) = single_instance::acquire_settings_instance() {
            settings_ui::run_settings_window();
        }
    } else if let Some(_guard) = single_instance::acquire_tray_instance() {
        tray::run_tray_app();
    }
}
