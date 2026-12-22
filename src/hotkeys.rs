//! Global shortcuts, active even when a game has the keyboard.

use crate::command::Command;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use tao::event_loop::EventLoopProxy;

const MODIFIERS: Modifiers = Modifiers::ALT.union(Modifiers::SHIFT);

pub struct Hotkeys {
    /// The shortcuts stay registered as long as the manager exists.
    manager: Option<GlobalHotKeyManager>,
    /// False if another program already uses at least one shortcut.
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
        // Every shortcut is tried, even if one is refused.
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

    /// Releases the shortcuts, so that a new instance can take them.
    pub fn release(&mut self) {
        self.manager = None;
    }
}
