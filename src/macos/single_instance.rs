//! Per-user instance locks and signals between the menu bar and settings processes.

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;

use crate::config;

const TRAY_LOCK: &str = "tray.lock";
const SETTINGS_LOCK: &str = "settings.lock";
const MODEL_READY: &str = "model-ready";
const RELOAD: &str = "reload-settings";
const SHOW_SETTINGS: &str = "show-settings";
const FOCUS_SETTINGS: &str = "focus-settings";

pub struct InstanceGuard {
    _file: File,
}

fn try_lock(name: &str) -> io::Result<Option<InstanceGuard>> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(config::config_dir().join(name))?;
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
        return Ok(Some(InstanceGuard { _file: file }));
    }
    let error = io::Error::last_os_error();
    if error.kind() == io::ErrorKind::WouldBlock {
        Ok(None)
    } else {
        Err(error)
    }
}

fn signal(name: &str) {
    if let Err(error) = File::create(config::config_dir().join(name)) {
        eprintln!("openwispr: could not signal {name}: {error}");
    }
}

fn take(name: &str) -> bool {
    fs::remove_file(config::config_dir().join(name)).is_ok()
}

fn acquire(name: &str, existing: &str) -> Option<InstanceGuard> {
    match try_lock(name) {
        Ok(Some(guard)) => Some(guard),
        Ok(None) => {
            signal(existing);
            None
        }
        Err(error) => {
            eprintln!("openwispr: could not open {name}: {error}");
            None
        }
    }
}

pub fn acquire_tray_instance() -> Option<InstanceGuard> {
    let guard = acquire(TRAY_LOCK, SHOW_SETTINGS)?;
    set_model_ready(false);
    Some(guard)
}

pub fn acquire_settings_instance() -> Option<InstanceGuard> {
    acquire(SETTINGS_LOCK, FOCUS_SETTINGS)
}

pub fn should_focus_settings() -> bool {
    take(FOCUS_SETTINGS)
}

pub fn signal_config_reload() {
    signal(RELOAD);
}

pub fn take_reload() -> bool {
    take(RELOAD)
}

pub fn take_show_settings() -> bool {
    take(SHOW_SETTINGS)
}

pub fn set_model_ready(ready: bool) {
    if ready {
        signal(MODEL_READY);
    } else {
        take(MODEL_READY);
    }
}

pub fn is_model_ready_flag() -> bool {
    config::config_dir().join(MODEL_READY).is_file() && matches!(try_lock(TRAY_LOCK), Ok(None))
}
