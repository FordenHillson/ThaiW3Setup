//! Platform-specific helpers kept deliberately minimal.

use std::path::Path;
use std::process::Command;

pub const WINDOWS: bool = cfg!(target_os = "windows");
pub const MACOS: bool = cfg!(target_os = "macos");

/// Show a folder in Explorer / Finder. Never panics; a failure is only a convenience lost.
pub fn open_folder(path: &Path) {
    let result = if WINDOWS {
        Command::new("explorer").arg(path).spawn()
    } else if MACOS {
        Command::new("open").arg(path).spawn()
    } else {
        Command::new("xdg-open").arg(path).spawn()
    };

    if let Err(err) = result {
        tracing::warn!(?path, %err, "cannot open folder");
    }
}
