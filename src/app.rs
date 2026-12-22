//! Fenêtre principale et boucle d'événements.

use crate::{
    command::Command,
    data_dir,
    hotkeys::Hotkeys,
    overlay::Overlay,
    pip,
    update::{self, Update},
    webview::{self, Page},
    Result,
};
use std::{path::Path, process, thread};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget},
    window::{Icon, Window, WindowBuilder, WindowId},
};
use wry::{WebContext, WebView};

const PAGE: &[u8] = include_bytes!("../assets/index.html");
const ICON: &[u8] = include_bytes!("../assets/icon.rgba");
const ICON_SIZE: u32 = 64;

/// Avancement d'une mise à jour, tel qu'affiché par la page principale.
#[derive(Clone, Copy)]
enum UpdateStep {
    Available,
    Installing,
    Failed,
}

impl UpdateStep {
    fn name(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Installing => "installing",
            Self::Failed => "failed",
        }
    }
}

struct App {
    // La vue est déclarée avant la fenêtre pour être détruite avant elle.
    view: WebView,
    window: Window,
    overlay: Overlay,
    hotkeys: Hotkeys,
    /// Présent tant que la fenêtre est réduite en mini-fenêtre.
    before_pip: Option<pip::Saved>,
    update: Option<(Update, UpdateStep)>,
    proxy: EventLoopProxy<Command>,
}

impl App {
    /// Exécute une commande. Renvoie vrai si l'application doit s'arrêter.
    fn handle(&mut self, command: Command) -> bool {
        match command {
            Command::Pip(true) => self.enter_pip(),
            Command::Pip(false) => self.leave_pip(),
            Command::Measure(json) => self.overlay.show_measure(&json),
            Command::DragOverlay => self.overlay.drag(),
            Command::Ready { locked } => {
                // Une page qui vient de se charger n'est jamais en mini-fenêtre.
                self.leave_pip();
                self.lock_overlay(locked);
                self.publish_update();
            }
            Command::LockOverlay(locked) => self.lock_overlay(locked),
            Command::ToggleLock => self.lock_overlay(!self.overlay.is_locked()),
            Command::ToggleOverlay => {
                self.overlay.toggle();
                self.publish_overlay_state();
            }
            Command::UpdateFound(update) => {
                self.update = Some((update, UpdateStep::Available));
                self.publish_update();
            }
            Command::InstallUpdate => self.install_update(),
            Command::UpdateFailed => self.set_update_step(UpdateStep::Failed),
            Command::UpdateInstalled(exe) => return self.restart(&exe),
            Command::OpenReleasePage => open_in_browser(update::RELEASE_PAGE),
            Command::OpenSourcePage => open_in_browser(env!("CARGO_PKG_REPOSITORY")),
        }
        false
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

    fn install_update(&mut self) {
        let Some((update, step)) = &self.update else {
            return;
        };
        if matches!(step, UpdateStep::Installing) {
            return;
        }
        let (update, proxy) = (update.clone(), self.proxy.clone());
        thread::spawn(move || {
            let result = update::install(&update);
            let _ =
                proxy.send_event(result.map_or(Command::UpdateFailed, Command::UpdateInstalled));
        });
        self.set_update_step(UpdateStep::Installing);
    }

    /// Lance la nouvelle version. Renvoie vrai si celle-ci doit lui laisser la place.
    fn restart(&mut self, exe: &Path) -> bool {
        self.overlay.save_position();
        self.hotkeys.release();
        let started = process::Command::new(exe).spawn().is_ok();
        if !started {
            self.set_update_step(UpdateStep::Failed);
        }
        started
    }

    fn set_update_step(&mut self, new: UpdateStep) {
        if let Some((_, step)) = &mut self.update {
            *step = new;
        }
        self.publish_update();
    }

    fn publish_update(&self) {
        if let Some((update, step)) = &self.update {
            // Un numéro de version valide ne contient ni guillemet ni barre oblique inverse.
            let _ = self.view.evaluate_script(&format!(
                "window.vvUpdate&&vvUpdate('{}','{}','{}')",
                step.name(),
                update.version,
                update::CURRENT
            ));
        }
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

/// Ouvre une adresse fixée dans le programme, jamais une adresse reçue d'une page.
fn open_in_browser(url: &'static str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let url: Vec<u16> = url.encode_utf16().chain(Some(0)).collect();
        // SAFETY : l'adresse finit par un zéro et vit jusqu'à la fin de l'appel.
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                std::ptr::null(),
                url.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = url;
}

/// Cherche une mise à jour sans retarder le démarrage. Hors ligne, il ne se passe rien.
fn look_for_update(proxy: EventLoopProxy<Command>) {
    // Un programme en cours de développement ne doit pas se remplacer.
    if cfg!(debug_assertions) {
        return;
    }
    thread::spawn(move || {
        update::clean_up();
        if let Ok(Some(update)) = update::check() {
            let _ = proxy.send_event(Command::UpdateFound(update));
        }
    });
}

fn build_window(target: &EventLoopWindowTarget<Command>) -> Result<Window> {
    let icon = Icon::from_rgba(ICON.to_vec(), ICON_SIZE, ICON_SIZE)?;
    Ok(WindowBuilder::new()
        .with_title(format!("Variomètre vocal {}", update::CURRENT))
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
        hotkeys: Hotkeys::register(proxy.clone()),
        before_pip: None,
        update: None,
        proxy: proxy.clone(),
    };
    look_for_update(proxy);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(command) => {
                if app.handle(command) {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } if app.close(window_id) => *control_flow = ControlFlow::Exit,
            _ => {}
        }
    })
}
