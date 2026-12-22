//! Raccourcis globaux, actifs même quand un jeu a le clavier.

use crate::command::Command;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use tao::event_loop::EventLoopProxy;

const MODIFIERS: Modifiers = Modifiers::ALT.union(Modifiers::SHIFT);

pub struct Hotkeys {
    /// Les raccourcis restent enregistrés tant que le gestionnaire existe.
    manager: Option<GlobalHotKeyManager>,
    /// Faux si au moins un raccourci est déjà pris par un autre programme.
    pub available: bool,
}

impl Hotkeys {
    pub fn register(proxy: EventLoopProxy<Command>) -> Self {
        let bindings = [
            (
                HotKey::new(Some(MODIFIERS), Code::KeyO),
                Command::ToggleOverlay,
            ),
            (
                HotKey::new(Some(MODIFIERS), Code::KeyL),
                Command::ToggleLock,
            ),
        ];
        let manager = GlobalHotKeyManager::new().ok();
        // Tous les raccourcis sont essayés, même si l'un d'eux est refusé.
        let registered = manager.as_ref().map_or(0, |m| {
            bindings
                .iter()
                .filter(|(key, _)| m.register(*key).is_ok())
                .count()
        });
        let available = registered == bindings.len();

        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state != HotKeyState::Pressed {
                return;
            }
            if let Some((_, command)) = bindings.iter().find(|(key, _)| key.id() == event.id) {
                let _ = proxy.send_event(command.clone());
            }
        }));
        Self { manager, available }
    }

    /// Libère les raccourcis, pour qu'une nouvelle instance puisse les prendre.
    pub fn release(&mut self) {
        self.manager = None;
    }
}
