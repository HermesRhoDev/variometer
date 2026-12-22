//! Variomètre vocal : fenêtre Windows native (`WebView2`) autour de l'interface.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod command;
mod hotkeys;
mod overlay;
mod pip;
mod update;
mod webview;

use std::{error::Error, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Dossier des réglages conservés d'un lancement à l'autre.
fn data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("Variometre"))
}

/// Sans console, une erreur au démarrage doit s'afficher dans une boîte de dialogue.
fn show_error(text: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let (text, title) = (wide(text), wide("Variomètre vocal"));
        // SAFETY : les deux chaînes finissent par un zéro et vivent jusqu'à la fin de l'appel.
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
    eprintln!("{text}");
}

fn main() {
    if let Err(e) = app::run() {
        show_error(&format!(
            "Impossible de démarrer : {e}\n\nVérifiez que « Microsoft Edge WebView2 Runtime » est installé."
        ));
    }
}
