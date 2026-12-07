//! Persistent settings for OpenWispr, stored as JSON in `%APPDATA%\OpenWispr\config.json`.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
pub const APP_NAME: &str = "OpenWispr";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub model_size: String,
    pub device: String,
    pub compute_type: String,
    pub language: String,
    pub input_device: String,
    pub beam_size: u32,
    pub vad_filter: bool,
    pub auto_punctuation: bool,
    pub spoken_punctuation: bool,
    pub custom_words: String,
    pub hotkey_mods: Vec<String>,
    pub push_to_talk: bool,
    pub paste_mode: bool,
    pub restore_clipboard: bool,
    pub theme: String,
    pub ui_language: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model_size: "small".to_string(),
            device: "cpu".to_string(),
            compute_type: "int8".to_string(),
            language: "ru".to_string(),
            input_device: String::new(),
            beam_size: 5,
            vad_filter: true,
            auto_punctuation: true,
            spoken_punctuation: false,
            custom_words: String::new(),
            hotkey_mods: vec!["ctrl".to_string(), "win".to_string()],
            push_to_talk: true,
            paste_mode: true,
            restore_clipboard: true,
            theme: "dark".to_string(),
            ui_language: "auto".to_string(),
        }
    }
}

pub fn config_dir() -> PathBuf {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    #[cfg(target_os = "macos")]
    let base = std::env::home_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("Library/Application Support");
    let path = base.join(APP_NAME);
    let _ = fs::create_dir_all(&path);
    path
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn load() -> Config {
    let path = config_path();
    let Ok(raw) = fs::read_to_string(path) else {
        return Config::default();
    };
    let mut cfg: Config = serde_json::from_str(&raw).unwrap_or_default();
    cfg.beam_size = cfg.beam_size.clamp(1, 5);
    if cfg.hotkey_mods.is_empty() {
        cfg.hotkey_mods = vec!["ctrl".to_string(), "win".to_string()];
    }
    cfg
}

pub fn save(cfg: &Config) -> std::io::Result<()> {
    let path = config_path();
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let mut pending = tempfile::NamedTempFile::new_in(config_dir())?;
    pending.write_all(json.as_bytes())?;
    pending.as_file().sync_all()?;
    pending.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(windows)]
pub use autostart::{autostart_enabled, set_autostart};

#[cfg(windows)]
mod autostart {
    use super::{APP_NAME, PathBuf, fs};
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ, RegCloseKey, RegCreateKeyExW,
        RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    };


    const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn legacy_startup_shortcut() -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(
            PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Startup")
                .join(format!("{APP_NAME}.lnk")),
        )
    }

    pub fn autostart_enabled() -> bool {
        if legacy_startup_shortcut().is_some_and(|p| p.exists()) {
            return true;
        }

        let subkey = to_wide(RUN_SUBKEY);
        let value_name = to_wide(APP_NAME);
        let mut hkey = std::ptr::null_mut();

        let status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
        if status != ERROR_SUCCESS {
            return false;
        }

        let mut data_type: u32 = 0;
        let mut data_len: u32 = 0;
        let query = unsafe {
            RegQueryValueExW(
                hkey,
                value_name.as_ptr(),
                std::ptr::null_mut(),
                &mut data_type,
                std::ptr::null_mut(),
                &mut data_len,
            )
        };
        unsafe { RegCloseKey(hkey) };
        query == ERROR_SUCCESS && data_len > 0
    }

    pub fn set_autostart(enabled: bool) {
        let subkey = to_wide(RUN_SUBKEY);
        let value_name = to_wide(APP_NAME);

        if !enabled {
            if let Some(lnk) = legacy_startup_shortcut() {
                let _ = fs::remove_file(lnk);
            }
            let mut hkey = std::ptr::null_mut();
            let status =
                unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey) };
            if status == ERROR_SUCCESS {
                unsafe {
                    RegDeleteValueW(hkey, value_name.as_ptr());
                    RegCloseKey(hkey);
                }
            }
            return;
        }

        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let cmd = format!("\"{}\"", exe.display());
        let wide_cmd = to_wide(&cmd);
        let mut hkey = std::ptr::null_mut();
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                std::ptr::null_mut(),
                0,
                KEY_WRITE,
                std::ptr::null_mut(),
                &mut hkey,
                std::ptr::null_mut(),
            )
        };
        if status == ERROR_SUCCESS {
            unsafe {
                RegSetValueExW(
                    hkey,
                    value_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide_cmd.as_ptr() as *const u8,
                    (wide_cmd.len() * std::mem::size_of::<u16>()) as u32,
                );
                RegCloseKey(hkey);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_python_schema() {
        let cfg = Config::default();
        assert_eq!(cfg.model_size, "small");
        assert_eq!(cfg.device, "cpu");
        assert_eq!(cfg.compute_type, "int8");
        assert_eq!(cfg.language, "ru");
        assert_eq!(cfg.beam_size, 5);
        assert!(cfg.vad_filter);
        assert!(cfg.auto_punctuation);
        assert!(!cfg.spoken_punctuation);
        assert_eq!(cfg.hotkey_mods, vec!["ctrl", "win"]);
        assert!(cfg.push_to_talk);
        assert!(cfg.paste_mode);
        assert!(cfg.restore_clipboard);
    }

    #[test]
    fn partial_json_deserializes_with_defaults() {
        let json = r#"{"model_size": "medium", "beam_size": 2}"#;
        let cfg: Config = serde_json::from_str(json).unwrap();
        assert_eq!(cfg.model_size, "medium");
        assert_eq!(cfg.beam_size, 2);
        assert_eq!(cfg.language, "ru");
        assert!(cfg.vad_filter);
    }
}
