//! Entry point: GUI by default, command line when arguments are given.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;

use std::process::ExitCode;

#[cfg(windows)]
fn attach_parent_console() {
    use windows_sys::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileType, FILE_TYPE_CHAR, FILE_TYPE_DISK, FILE_TYPE_PIPE,
    };
    use windows_sys::Win32::System::Console::{
        AttachConsole, GetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
    };

    unsafe {
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        let err = GetStdHandle(STD_ERROR_HANDLE);
        let has_handle = |h: HANDLE| {
            !h.is_null()
                && h != INVALID_HANDLE_VALUE
                && matches!(GetFileType(h), FILE_TYPE_DISK | FILE_TYPE_CHAR | FILE_TYPE_PIPE)
        };
        if !(has_handle(out) && has_handle(err)) {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

#[cfg(not(windows))]
fn attach_parent_console() {}

fn main() -> ExitCode {
    if std::env::args_os().len() > 1 {
        attach_parent_console();
        return cli::run_cli();
    }
    thaiw3_setup_lib::run();
    ExitCode::SUCCESS
}
