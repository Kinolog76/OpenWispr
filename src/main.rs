#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod config;
mod i18n;
mod settings_ui;
mod single_instance;
mod textproc;
mod transcriber;
mod tray;
mod ui;
mod vad;
mod win_input;

use std::time::Duration;
use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
use windows_sys::Win32::UI::HiDpi::{PROCESS_SYSTEM_DPI_AWARE, SetProcessDpiAwareness};

fn enable_dpi_awareness() {
    unsafe {
        let _ = SetProcessDpiAwareness(PROCESS_SYSTEM_DPI_AWARE);
    }
}

fn attach_parent_console() {
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn selftest(seconds: u64) {
    attach_parent_console();
    let cfg = config::load();
    let default_mic = audio::default_input_device_name().unwrap_or_else(|| "<none>".to_string());
    println!("Default input: {default_mic}");
    println!("Loading model '{}' (downloading if needed)...", cfg.model_size);

    let engine = match transcriber::WhisperEngine::load(&cfg.model_size, &cfg.device) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("ERROR: {err}");
            return;
        }
    };

    println!("\n>>> RECORDING {seconds}s - SPEAK NOW <<<\n");
    let rec = audio::Recorder::new();
    if !rec.start(&cfg.input_device) {
        eprintln!("ERROR: microphone did not open.");
        return;
    }
    std::thread::sleep(Duration::from_secs(seconds));
    let Some(pcm) = rec.stop() else {
        eprintln!("ERROR: no audio captured.");
        return;
    };

    match engine.transcribe(&cfg, &pcm) {
        Ok(res) => {
            println!("\n==== RESULT (lang={}) ====", res.detected_language);
            if res.text.is_empty() {
                println!("(nothing recognized)");
            } else {
                println!("{}", res.text);
            }
        }
        Err(err) => {
            eprintln!("ERROR: transcription failed: {err}");
        }
    }
}

fn main() {
    enable_dpi_awareness();
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--selftest") {
        selftest(5);
    } else if args.iter().any(|a| a == "--settings") {
        if let Some(_guard) = single_instance::acquire_settings_instance() {
            settings_ui::run_settings_window();
        }
    } else if let Some(_guard) = single_instance::acquire_tray_instance() {
        tray::run_tray_app();
    }
}
