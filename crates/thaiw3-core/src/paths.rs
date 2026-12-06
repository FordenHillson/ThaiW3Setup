//! Application data, cache, and bundled asset directories.
//!
//! Preserves v0.x directory layout (`%APPDATA%\ThaiW3Setup` on Windows,
//! `~/Library/Application Support/ThaiW3Setup` on macOS, and `THAIW3SETUP_DATA` override).

use std::env;
use std::fs;
use std::path::PathBuf;

use crate::osutil::{MACOS, WINDOWS};
use crate::APP_NAME;

/// Locate the bundled `assets/` directory across dev and packaged layouts.
pub fn assets_dir() -> PathBuf {
    let is_valid = |p: &PathBuf| p.join("fonts").is_dir() && p.join("storybook.bundle").is_file();
    if let Ok(exe) = env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let sibling = exe_dir.join("assets");
            if is_valid(&sibling) {
                return sibling;
            }
            // macOS .app bundle: Contents/MacOS/<exe> -> Contents/Resources/assets
            if MACOS {
                if let Some(contents) = exe_dir.parent() {
                    let res = contents.join("Resources").join("assets");
                    if is_valid(&res) {
                        return res;
                    }
                }
            }
        }
    }

    // Fallback for cargo run / cargo test from workspace root or crate dir
    let manifest_assets = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("assets");
    if is_valid(&manifest_assets) {
        return manifest_assets;
    }

    PathBuf::from("assets")
}

/// Settings and cache root; `THAIW3SETUP_DATA` overrides it so tests stay out of the real profile.
pub fn app_data_dir() -> PathBuf {
    let path = if let Ok(override_dir) = env::var("THAIW3SETUP_DATA") {
        if !override_dir.is_empty() {
            PathBuf::from(override_dir)
        } else {
            default_data_dir()
        }
    } else {
        default_data_dir()
    };

    let _ = fs::create_dir_all(&path);
    path
}

fn default_data_dir() -> PathBuf {
    let root = if WINDOWS {
        env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(home_dir)
            .unwrap_or_else(|| PathBuf::from("."))
    } else if MACOS {
        home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library")
            .join("Application Support")
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                home_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join(".config")
            })
    };

    root.join(APP_NAME)
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
}

/// Human-friendly label for the settings folder in user-facing messages.
pub fn app_data_label() -> String {
    if WINDOWS {
        "%APPDATA%".to_string()
    } else {
        app_data_dir().display().to_string()
    }
}

/// Cache directory inside `app_data_dir()`.
pub fn cache_dir() -> PathBuf {
    let path = app_data_dir().join("cache");
    let _ = fs::create_dir_all(&path);
    path
}

#[cfg(test)]
pub(crate) static TEST_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_data_dir_respects_env_override_and_creates_dirs() {
        let _guard = TEST_ENV_LOCK.lock().unwrap();
        let temp_root = env::temp_dir().join(format!("thaiw3_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_root);

        let prev = env::var_os("THAIW3SETUP_DATA");
        // Safety: serialized by ENV_LOCK across unit tests in this module.
        unsafe { env::set_var("THAIW3SETUP_DATA", &temp_root) };

        let data = app_data_dir();
        let cache = cache_dir();
        assert_eq!(data, temp_root);
        assert_eq!(cache, temp_root.join("cache"));
        assert!(data.is_dir());
        assert!(cache.is_dir());

        match prev {
            Some(v) => unsafe { env::set_var("THAIW3SETUP_DATA", v) },
            None => unsafe { env::remove_var("THAIW3SETUP_DATA") },
        }
        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn assets_dir_finds_workspace_assets() {
        let dir = assets_dir();
        assert!(dir.is_dir(), "expected assets dir at {}", dir.display());
    }
}
