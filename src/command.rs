//! Commandes envoyées à la boucle principale par les pages et les raccourcis.

use crate::update::Update;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Passer en mini-fenêtre (`true`) ou en sortir (`false`).
    Pip(bool),
    /// La page principale vient de se charger, avec le verrouillage enregistré.
    Ready {
        locked: bool,
    },
    ToggleOverlay,
    LockOverlay(bool),
    ToggleLock,
    DragOverlay,
    /// Mesure à afficher dans l'overlay, au format JSON.
    Measure(String),
    /// Une version plus récente est publiée.
    UpdateFound(Update),
    /// L'utilisateur accepte la mise à jour.
    InstallUpdate,
    /// La nouvelle version est en place, à ce chemin.
    UpdateInstalled(PathBuf),
    UpdateFailed,
    /// Ouvrir la page de téléchargement dans le navigateur.
    OpenReleasePage,
    /// Ouvrir la page du code source dans le navigateur.
    OpenSourcePage,
}

impl Command {
    /// Lit un message envoyé par une page avec `window.ipc.postMessage`.
    pub fn parse(message: &str) -> Option<Self> {
        if let Some(json) = message.strip_prefix("ov:data:") {
            return Some(Self::Measure(json.to_owned()));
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
    use super::Command;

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
        for message in ["", "ov:", "ov:lock:2", "pip:on ", "autre"] {
            assert_eq!(Command::parse(message), None, "{message}");
        }
    }
}
