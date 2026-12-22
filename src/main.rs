//! Vocal Variometer: native Windows window (`WebView2`) around the interface.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod command;
mod hotkeys;
mod language;
mod overlay;
mod pip;
mod update;
mod webview;

use language::Language;
use std::{error::Error, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Folder of the settings kept between launches.
fn data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("Variometre"))
}

/// Without a console, a startup error must be shown in a dialog box.
fn show_error(title: &str, text: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let (text, title) = (wide(text), wide(title));
        // SAFETY: both strings are zero-terminated and outlive the call.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    #[cfg(not(windows))]
    eprintln!("{title}: {text}");
}

fn main() {
    if let Err(e) = app::run() {
        let language = Language::system();
        show_error(language.app_name(), &language.startup_error(&*e));
    }
}
