//! Overlay: small transparent window shown on top of other applications.

use crate::{
    command::Command,
    data_dir,
    language::Language,
    webview::{self, Page},
    Result,
};
use std::path::PathBuf;
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event_loop::{EventLoopProxy, EventLoopWindowTarget},
    window::{Window, WindowBuilder, WindowId},
};
use wry::{WebContext, WebView};

const PAGE: &[u8] = include_bytes!("../assets/overlay.html");
/// Distance to the corner of the screen when no position is saved.
const MARGIN: i32 = 24;
/// Part of the overlay that must stay on the screen, in pixels.
const MIN_VISIBLE: i64 = 100;

pub struct Overlay {
    // The view is declared before the window so that it is dropped first.
    view: WebView,
    window: Window,
    shown: bool,
    locked: bool,
}

impl Overlay {
    pub fn new(
        target: &EventLoopWindowTarget<Command>,
        context: &mut WebContext,
        proxy: EventLoopProxy<Command>,
    ) -> Result<Self> {
        let window = build_window(target)?;
        let page = Page {
            html: PAGE,
            microphone: false,
            overlay: true,
        };
        let view = webview::build(&window, context, proxy, &page)?;
        place(&window);
        Ok(Self {
            view,
            window,
            shown: false,
            locked: false,
        })
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    pub fn is_shown(&self) -> bool {
        self.shown
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    pub fn toggle(&mut self) {
        if self.shown {
            self.hide();
        } else {
            self.shown = true;
            show_without_focus(&self.window);
            self.apply_lock();
        }
    }

    pub fn hide(&mut self) {
        self.save_position();
        self.shown = false;
        self.window.set_visible(false);
    }

    /// Locked: clicks go through the overlay. Unlocked: it can be moved.
    pub fn set_locked(&mut self, locked: bool) {
        self.locked = locked;
        self.apply_lock();
        self.save_position();
    }

    pub fn set_language(&self, language: Language) {
        let _ = self
            .view
            .evaluate_script(&format!("window.I18N&&I18N.use('{}')", language.code()));
    }

    pub fn drag(&self) {
        let _ = self.window.drag_window();
    }

    /// Shows a reading, already turned into JSON by the main page.
    pub fn show_measure(&self, json: &str) {
        if self.shown {
            let _ = self
                .view
                .evaluate_script(&format!("window.push&&push({json})"));
        }
    }

    /// A hidden overlay cannot have been moved: its saved position is still right.
    pub fn save_position(&self) {
        if !self.shown {
            return;
        }
        if let (Ok(p), Some(file)) = (self.window.outer_position(), position_file()) {
            if let Some(dir) = file.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(file, format!("{} {}", p.x, p.y));
        }
    }

    fn apply_lock(&self) {
        let locked = self.locked;
        let _ = self.window.set_ignore_cursor_events(locked);
        self.window.set_focusable(!locked);
        let _ = self
            .view
            .evaluate_script(&format!("window.setLocked&&setLocked({locked})"));
    }
}

fn build_window(target: &EventLoopWindowTarget<Command>) -> Result<Window> {
    let builder = WindowBuilder::new()
        .with_title("Vocal Variometer – overlay")
        .with_inner_size(LogicalSize::new(300.0, 220.0))
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_always_on_top(true)
        .with_focused(false)
        .with_visible(false);
    #[cfg(windows)]
    let builder = {
        use tao::platform::windows::WindowBuilderExtWindows;
        builder
            .with_skip_taskbar(true)
            .with_undecorated_shadow(false)
    };
    Ok(builder.build(target)?)
}

/// Shows the window without taking the keyboard from the current game or application.
fn show_without_focus(window: &Window) {
    #[cfg(windows)]
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};

    // SAFETY: call without arguments, which returns a possibly null handle.
    #[cfg(windows)]
    let previous = unsafe { GetForegroundWindow() };
    window.set_visible(true);
    window.set_always_on_top(true);
    #[cfg(windows)]
    if !previous.is_null() {
        // SAFETY: Windows safely rejects a handle that is no longer valid.
        unsafe { SetForegroundWindow(previous) };
    }
}

fn position_file() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("overlay.pos"))
}

/// Last known position if it is still on a screen, otherwise the top left corner.
fn place(window: &Window) {
    let saved = position_file()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .and_then(|text| parse_position(&text))
        .filter(|&p| {
            window
                .available_monitors()
                .any(|m| is_visible(p, m.position(), m.size()))
        });
    let fallback = || {
        window.primary_monitor().map(|m| {
            let origin = m.position();
            PhysicalPosition::new(origin.x + MARGIN, origin.y + MARGIN)
        })
    };
    if let Some(p) = saved.or_else(fallback) {
        window.set_outer_position(p);
    }
}

fn parse_position(text: &str) -> Option<PhysicalPosition<i32>> {
    let mut numbers = text.split_whitespace().map(str::parse);
    Some(PhysicalPosition::new(
        numbers.next()?.ok()?,
        numbers.next()?.ok()?,
    ))
}

fn is_visible(
    p: PhysicalPosition<i32>,
    origin: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> bool {
    let inside = |value: i32, start: i32, length: u32| {
        let (value, start) = (i64::from(value), i64::from(start));
        value >= start && value < start + i64::from(length) - MIN_VISIBLE
    };
    inside(p.x, origin.x, size.width) && inside(p.y, origin.y, size.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_saved_position() {
        assert_eq!(
            parse_position("-120 45\n"),
            Some(PhysicalPosition::new(-120, 45))
        );
    }

    #[test]
    fn ignores_damaged_position() {
        for text in ["", "12", "a b", "12 b", "99999999999 0"] {
            assert_eq!(parse_position(text), None, "{text}");
        }
    }

    #[test]
    fn position_must_be_on_the_monitor() {
        let visible = |x, y| {
            is_visible(
                PhysicalPosition::new(x, y),
                PhysicalPosition::new(-1920, 0),
                PhysicalSize::new(1920, 1080),
            )
        };
        assert!(visible(-1920, 0));
        assert!(visible(-101, 979));
        assert!(!visible(-100, 0));
        assert!(!visible(-1921, 0));
        assert!(!visible(-500, 980));
        assert!(!visible(i32::MAX, i32::MIN));
    }
}
