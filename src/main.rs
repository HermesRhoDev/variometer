// Variomètre vocal : fenêtre Windows native (WebView2) autour de l'interface.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{borrow::Cow, path::PathBuf};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopWindowTarget},
    window::{Icon, Window, WindowBuilder},
};
use wry::{
    http::{header::CONTENT_TYPE, Request, Response},
    PermissionKind, PermissionResponse, WebContext, WebView, WebViewBuilder,
};

const PAGE: &[u8] = include_bytes!("../assets/index.html");
const OVERLAY_PAGE: &[u8] = include_bytes!("../assets/overlay.html");

/// Les deux vues partagent le même moteur : leurs options doivent être identiques.
/// Les trois dernières évitent que la détection ralentisse quand la fenêtre est réduite.
#[cfg(windows)]
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --autoplay-policy=no-user-gesture-required --disable-background-timer-throttling \
     --disable-renderer-backgrounding --disable-backgrounding-occluded-windows";

#[derive(Debug)]
enum Msg {
    Pip(bool),
    /// Message de la page principale ou de l'overlay.
    Overlay(String),
    Hotkey(u32),
}

/// Taille et position de la fenêtre avant le passage en mini-fenêtre.
struct Saved {
    size: PhysicalSize<u32>,
    pos: Option<PhysicalPosition<i32>>,
    maximized: bool,
}

fn enter_pip(window: &Window) -> Saved {
    let saved = Saved {
        size: window.inner_size(),
        pos: window.outer_position().ok(),
        maximized: window.is_maximized(),
    };
    window.set_maximized(false);
    window.set_min_inner_size(None::<LogicalSize<f64>>);
    window.set_inner_size(LogicalSize::new(300.0, 230.0));
    window.set_always_on_top(true);
    if let Some(monitor) = window.current_monitor() {
        let s = monitor.scale_factor();
        let origin = monitor.position();
        let size = monitor.size();
        window.set_outer_position(PhysicalPosition::new(
            origin.x + size.width as i32 - (330.0 * s) as i32,
            origin.y + size.height as i32 - (340.0 * s) as i32,
        ));
    }
    saved
}

fn leave_pip(window: &Window, saved: Saved) {
    window.set_always_on_top(false);
    window.set_min_inner_size(Some(LogicalSize::new(800.0, 560.0)));
    window.set_inner_size(saved.size);
    if let Some(pos) = saved.pos {
        window.set_outer_position(pos);
    }
    window.set_maximized(saved.maximized);
}

fn data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("Variometre"))
}

fn page(body: &'static [u8]) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .header(CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Cow::Borrowed(body))
        .expect("réponse valide")
}

fn is_local(url: &str) -> bool {
    url.starts_with("app://localhost") || url.starts_with("https://app.localhost")
}

fn overlay_window(target: &EventLoopWindowTarget<Msg>) -> Result<Window, Box<dyn std::error::Error>> {
    let builder = WindowBuilder::new()
        .with_title("Variomètre – overlay")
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
        builder.with_skip_taskbar(true).with_undecorated_shadow(false)
    };
    Ok(builder.build(target)?)
}

fn position_file() -> Option<PathBuf> {
    data_dir().map(|d| d.join("overlay.pos"))
}

/// Dernière position connue si elle est toujours sur un écran, sinon en haut à gauche.
fn place_overlay(window: &Window) {
    let saved = position_file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|t| {
            let mut it = t.split_whitespace().map(str::parse::<i32>);
            Some(PhysicalPosition::new(it.next()?.ok()?, it.next()?.ok()?))
        })
        .filter(|p| {
            window.available_monitors().any(|m| {
                let (o, s) = (m.position(), m.size());
                p.x >= o.x
                    && p.y >= o.y
                    && p.x < o.x + s.width as i32 - 100
                    && p.y < o.y + s.height as i32 - 100
            })
        });
    let fallback = window.primary_monitor().map(|m| {
        PhysicalPosition::new(m.position().x + 24, m.position().y + 24)
    });
    if let Some(p) = saved.or(fallback) {
        window.set_outer_position(p);
    }
}

fn save_position(window: &Window) {
    if let (Ok(p), Some(file)) = (window.outer_position(), position_file()) {
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(file, format!("{} {}", p.x, p.y));
    }
}

/// Affiche l'overlay sans retirer le clavier au jeu ou à l'application en cours.
fn show_without_focus(window: &Window) {
    #[cfg(windows)]
    let previous = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() };
    window.set_visible(true);
    window.set_always_on_top(true);
    #[cfg(windows)]
    unsafe {
        if !previous.is_null() {
            windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(previous);
        }
    }
}

/// Verrouillé : les clics traversent l'overlay. Déverrouillé : on peut le déplacer.
fn apply_lock(window: &Window, view: &WebView, locked: bool) {
    let _ = window.set_ignore_cursor_events(locked);
    window.set_focusable(!locked);
    let _ = view.evaluate_script(&format!("window.setLocked&&setLocked({locked})"));
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<Msg>::with_user_event().build();
    let icon = Icon::from_rgba(include_bytes!("../assets/icon.rgba").to_vec(), 64, 64)?;
    let window = WindowBuilder::new()
        .with_title("Variomètre vocal")
        .with_window_icon(Some(icon))
        .with_inner_size(LogicalSize::new(1200.0, 700.0))
        .with_min_inner_size(LogicalSize::new(800.0, 560.0))
        .with_maximized(true)
        .build(&event_loop)?;

    let proxy = event_loop.create_proxy();
    let mut context = WebContext::new(data_dir());

    let ipc = proxy.clone();
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("app".into(), |_id, _req| page(PAGE))
        // Seules les pages intégrées peuvent être affichées : le micro ne va à aucun site externe.
        .with_navigation_handler(|url| is_local(&url))
        .with_permission_handler(|kind| match kind {
            PermissionKind::Microphone => PermissionResponse::Allow,
            _ => PermissionResponse::Default,
        })
        .with_ipc_handler(move |req: Request<String>| {
            let msg = match req.body().as_str() {
                "pip:on" => Msg::Pip(true),
                "pip:off" => Msg::Pip(false),
                other => Msg::Overlay(other.to_string()),
            };
            let _ = ipc.send_event(msg);
        })
        .with_url("app://localhost/");

    // Sous Windows, une origine https est nécessaire pour accéder au micro.
    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        builder
            .with_https_scheme(true)
            .with_additional_browser_args(BROWSER_ARGS)
    };
    let webview = builder.build(&window)?;

    let overlay = overlay_window(&event_loop)?;
    let ipc = proxy.clone();
    let builder = WebViewBuilder::new_with_web_context(&mut context)
        .with_custom_protocol("app".into(), |_id, _req| page(OVERLAY_PAGE))
        .with_navigation_handler(|url| is_local(&url))
        .with_transparent(true)
        .with_focused(false)
        .with_ipc_handler(move |req: Request<String>| {
            let _ = ipc.send_event(Msg::Overlay(req.body().clone()));
        })
        .with_url("app://localhost/");
    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        builder
            .with_https_scheme(true)
            .with_additional_browser_args(BROWSER_ARGS)
    };
    let overlay_view = builder.build(&overlay)?;
    place_overlay(&overlay);

    // Raccourcis globaux, actifs même quand un jeu a le clavier.
    let toggle_key = HotKey::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::KeyO);
    let lock_key = HotKey::new(Some(Modifiers::ALT | Modifiers::SHIFT), Code::KeyL);
    let hotkeys = GlobalHotKeyManager::new().ok();
    let hotkeys_ok = hotkeys.as_ref().is_some_and(|m| {
        let a = m.register(toggle_key).is_ok();
        let b = m.register(lock_key).is_ok();
        a && b
    });
    let keys = proxy.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            let _ = keys.send_event(Msg::Hotkey(e.id));
        }
    }));

    let mut saved: Option<Saved> = None;
    let (mut shown, mut locked) = (false, false);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let _keep = &hotkeys;

        // Traduit les raccourcis et les messages en une même commande.
        let command = match &event {
            Event::UserEvent(Msg::Overlay(m)) => Some(m.clone()),
            Event::UserEvent(Msg::Hotkey(id)) if *id == toggle_key.id() => Some("ov:toggle".into()),
            Event::UserEvent(Msg::Hotkey(id)) if *id == lock_key.id() => {
                Some(format!("ov:lock:{}", u8::from(!locked)))
            }
            _ => None,
        };
        if let Some(command) = command {
            if let Some(json) = command.strip_prefix("ov:data:") {
                if shown {
                    let _ = overlay_view.evaluate_script(&format!("window.push&&push({json})"));
                }
                return;
            }
            match command.as_str() {
                "ov:drag" => {
                    let _ = overlay.drag_window();
                    return;
                }
                "ov:toggle" => {
                    shown = !shown;
                    if shown {
                        show_without_focus(&overlay);
                        apply_lock(&overlay, &overlay_view, locked);
                    } else {
                        save_position(&overlay);
                        overlay.set_visible(false);
                    }
                }
                "ov:lock:1" | "ov:ready:1" => {
                    locked = true;
                    apply_lock(&overlay, &overlay_view, locked);
                }
                "ov:lock:0" | "ov:ready:0" => {
                    locked = false;
                    apply_lock(&overlay, &overlay_view, locked);
                    save_position(&overlay);
                }
                _ => return,
            }
            let _ = webview.evaluate_script(&format!(
                "window.vvOverlayState&&vvOverlayState({shown},{locked},{hotkeys_ok})"
            ));
            return;
        }

        match event {
            Event::UserEvent(Msg::Pip(true)) if saved.is_none() => {
                saved = Some(enter_pip(&window));
            }
            Event::UserEvent(Msg::Pip(false)) => {
                if let Some(s) = saved.take() {
                    leave_pip(&window, s);
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                save_position(&overlay);
                if window_id == window.id() {
                    *control_flow = ControlFlow::Exit;
                } else {
                    shown = false;
                    overlay.set_visible(false);
                    let _ = webview.evaluate_script(&format!(
                        "window.vvOverlayState&&vvOverlayState(false,{locked},{hotkeys_ok})"
                    ));
                }
            }
            _ => {}
        }
    })
}

/// Sans console, une erreur au démarrage doit s'afficher dans une boîte de dialogue.
fn show_error(text: &str) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        MessageBoxW(
            std::ptr::null_mut(),
            wide(text).as_ptr(),
            wide("Variomètre vocal").as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
    #[cfg(not(windows))]
    eprintln!("{text}");
}

fn main() {
    if let Err(e) = run() {
        show_error(&format!(
            "Impossible de démarrer : {e}\n\nVérifiez que « Microsoft Edge WebView2 Runtime » est installé."
        ));
    }
}
