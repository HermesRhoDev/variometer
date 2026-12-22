//! Commands sent to the main loop by the pages and the shortcuts.

use crate::{language::Language, update::Update};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Enter (`true`) or leave (`false`) the mini window.
    Pip(bool),
    /// The main page has just loaded, with the saved lock state.
    Ready {
        locked: bool,
    },
    ToggleOverlay,
    LockOverlay(bool),
    ToggleLock,
    DragOverlay,
    /// The language chosen in the main page.
    SetLanguage(Language),
    /// Reading to show in the overlay, as JSON.
    Measure(String),
    /// A newer version is published.
    UpdateFound(Update),
    /// The user accepts the update.
    InstallUpdate,
    /// The new version is in place, at this path.
    UpdateInstalled(PathBuf),
    UpdateFailed,
    /// Open the download page in the browser.
    OpenReleasePage,
    /// Open the source code page in the browser.
    OpenSourcePage,
}

impl Command {
    /// Reads a message sent by a page with `window.ipc.postMessage`.
    pub fn parse(message: &str) -> Option<Self> {
        if let Some(json) = message.strip_prefix("ov:data:") {
            return Some(Self::Measure(json.to_owned()));
        }
        if let Some(code) = message.strip_prefix("lang:") {
            return Language::from_code(code).map(Self::SetLanguage);
        }
        Some(match message {
            "pip:on" => Self::Pip(true),
            "pip:off" => Self::Pip(false),
            "ov:ready:1" => Self::Ready { locked: true },
            "ov:ready:0" => Self::Ready { locked: false },
            "ov:toggle" => Self::ToggleOverlay,
            "ov:lock:1" => Self::LockOverlay(true),
            "ov:lock:0" => Self::LockOverlay(false),
            "ov:drag" => Self::DragOverlay,
            "update:install" => Self::InstallUpdate,
            "update:open" => Self::OpenReleasePage,
            "source:open" => Self::OpenSourcePage,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Command, Language};

    #[test]
    fn reads_known_messages() {
        for (message, expected) in [
            ("pip:on", Command::Pip(true)),
            ("pip:off", Command::Pip(false)),
            ("ov:ready:1", Command::Ready { locked: true }),
            ("ov:ready:0", Command::Ready { locked: false }),
            ("ov:toggle", Command::ToggleOverlay),
            ("ov:lock:1", Command::LockOverlay(true)),
            ("ov:lock:0", Command::LockOverlay(false)),
            ("ov:drag", Command::DragOverlay),
            ("lang:en", Command::SetLanguage(Language::English)),
            ("lang:fr", Command::SetLanguage(Language::French)),
            ("update:install", Command::InstallUpdate),
            ("update:open", Command::OpenReleasePage),
            ("source:open", Command::OpenSourcePage),
            (
                "ov:data:{\"f\":440}",
                Command::Measure("{\"f\":440}".into()),
            ),
        ] {
            assert_eq!(Command::parse(message), Some(expected), "{message}");
        }
    }

    #[test]
    fn ignores_unknown_messages() {
        for message in ["", "ov:", "ov:lock:2", "pip:on ", "lang:xx", "other"] {
            assert_eq!(Command::parse(message), None, "{message}");
        }
    }
}
