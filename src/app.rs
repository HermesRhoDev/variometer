//! Fenêtre principale et boucle d'événements.

use crate::{
    command::Command,
    data_dir,
    hotkeys::Hotkeys,
    overlay::Overlay,
    pip,
    webview::{self, Page},
    Result,
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopWindowTarget},
    window::{Icon, Window, WindowBuilder, WindowId},
};
use wry::{WebContext, WebView};

const PAGE: &[u8] = include_bytes!("../assets/index.html");
const ICON: &[u8] = include_bytes!("../assets/icon.rgba");
const ICON_SIZE: u32 = 64;

struct App {
    // La vue est déclarée avant la fenêtre pour être détruite avant elle.
    view: WebView,
    window: Window,
    overlay: Overlay,
    hotkeys: Hotkeys,
    /// Présent tant que la fenêtre est réduite en mini-fenêtre.
    before_pip: Option<pip::Saved>,
}

impl App {
    fn handle(&mut self, command: Command) {
        match command {
            Command::Pip(true) => self.enter_pip(),
            Command::Pip(false) => self.leave_pip(),
            Command::Measure(json) => self.overlay.show_measure(&json),
            Command::DragOverlay => self.overlay.drag(),
            Command::Ready { locked } => {
                // Une page qui vient de se charger n'est jamais en mini-fenêtre.
                self.leave_pip();
                self.lock_overlay(locked);
            }
            Command::LockOverlay(locked) => self.lock_overlay(locked),
            Command::ToggleLock => self.lock_overlay(!self.overlay.is_locked()),
            Command::ToggleOverlay => {
                self.overlay.toggle();
                self.publish_overlay_state();
            }
        }
    }

    /// Ferme la fenêtre demandée. Renvoie vrai si l'application doit s'arrêter.
    fn close(&mut self, id: WindowId) -> bool {
        if id == self.overlay.id() {
            self.overlay.hide();
            self.publish_overlay_state();
            return false;
        }
        self.overlay.save_position();
        true
    }

    fn enter_pip(&mut self) {
        if self.before_pip.is_none() {
            self.before_pip = Some(pip::enter(&self.window));
        }
    }

    fn leave_pip(&mut self) {
        if let Some(saved) = self.before_pip.take() {
            pip::leave(&self.window, &saved);
        }
    }

    fn lock_overlay(&mut self, locked: bool) {
        self.overlay.set_locked(locked);
        self.publish_overlay_state();
    }

    /// Met à jour les boutons et les options de la page principale.
    fn publish_overlay_state(&self) {
        let _ = self.view.evaluate_script(&format!(
            "window.vvOverlayState&&vvOverlayState({},{},{})",
            self.overlay.is_shown(),
            self.overlay.is_locked(),
            self.hotkeys.available
        ));
    }
}

fn build_window(target: &EventLoopWindowTarget<Command>) -> Result<Window> {
    let icon = Icon::from_rgba(ICON.to_vec(), ICON_SIZE, ICON_SIZE)?;
    Ok(WindowBuilder::new()
        .with_title("Variomètre vocal")
        .with_window_icon(Some(icon))
        .with_inner_size(LogicalSize::new(1200.0, 700.0))
        .with_min_inner_size(pip::MIN_SIZE)
        .with_maximized(true)
        .build(target)?)
}

/// Lance l'application. Ne rend la main qu'en cas d'erreur au démarrage.
pub fn run() -> Result<()> {
    let event_loop = EventLoopBuilder::<Command>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let mut context = WebContext::new(data_dir());

    let window = build_window(&event_loop)?;
    let page = Page {
        html: PAGE,
        microphone: true,
        overlay: false,
    };
    let view = webview::build(&window, &mut context, proxy.clone(), &page)?;
    let mut app = App {
        view,
        window,
        overlay: Overlay::new(&event_loop, &mut context, proxy.clone())?,
        hotkeys: Hotkeys::register(proxy),
        before_pip: None,
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(command) => app.handle(command),
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } if app.close(window_id) => *control_flow = ControlFlow::Exit,
            _ => {}
        }
    })
}
