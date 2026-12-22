//! Création des vues web et règles de sécurité communes.

use crate::{command::Command, Result};
use std::borrow::Cow;
use tao::{event_loop::EventLoopProxy, window::Window};
use wry::{
    http::{
        header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE},
        Request, Response,
    },
    PermissionKind, PermissionResponse, WebContext, WebView, WebViewBuilder,
};

/// Aucune requête réseau : tout le contenu est intégré à la page.
const CSP: &str = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; \
     font-src data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// Les deux vues partagent le même moteur : leurs options doivent être identiques.
/// Les trois dernières évitent que la détection ralentisse quand la fenêtre est réduite.
#[cfg(windows)]
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --autoplay-policy=no-user-gesture-required --disable-background-timer-throttling \
     --disable-renderer-backgrounding --disable-backgrounding-occluded-windows";

/// Ce qui distingue une vue de l'autre.
pub struct Page {
    pub html: &'static [u8],
    pub microphone: bool,
    /// Vue transparente qui ne prend pas le clavier.
    pub overlay: bool,
}

pub fn build(
    window: &Window,
    context: &mut WebContext,
    proxy: EventLoopProxy<Command>,
    page: &Page,
) -> Result<WebView> {
    let Page {
        html,
        microphone,
        overlay,
    } = *page;
    let builder = WebViewBuilder::new_with_web_context(context)
        .with_custom_protocol("app".into(), move |_id, _request| response(html))
        // Seules les pages intégrées peuvent être affichées : le micro ne va à aucun site externe.
        .with_navigation_handler(|url| is_local(&url))
        .with_permission_handler(move |kind| match kind {
            PermissionKind::Microphone if microphone => PermissionResponse::Allow,
            _ => PermissionResponse::Deny,
        })
        .with_ipc_handler(move |request: Request<String>| {
            if let Some(command) = Command::parse(request.body()) {
                let _ = proxy.send_event(command);
            }
        })
        .with_transparent(overlay)
        .with_focused(!overlay)
        .with_url("app://localhost/");

    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        builder
            // Une origine https est nécessaire pour accéder au micro.
            .with_https_scheme(true)
            // Ni F5, ni menu « Actualiser » : recharger la page couperait l'écoute.
            .with_browser_accelerator_keys(false)
            .with_default_context_menus(false)
            .with_additional_browser_args(BROWSER_ARGS)
    };
    Ok(builder.build(window)?)
}

fn response(html: &'static [u8]) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .header(CONTENT_TYPE, "text/html; charset=utf-8")
        .header(CONTENT_SECURITY_POLICY, CSP)
        .body(Cow::Borrowed(html))
        .expect("les en-têtes sont constants et valides")
}

/// Vrai seulement pour l'hôte exact : `app.localhost.exemple.com` est refusé.
fn is_local(url: &str) -> bool {
    ["app://localhost", "https://app.localhost"]
        .iter()
        .filter_map(|origin| url.strip_prefix(origin))
        .any(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_built_in_pages() {
        for url in [
            "app://localhost",
            "app://localhost/",
            "https://app.localhost/",
            "https://app.localhost/#x",
        ] {
            assert!(is_local(url), "{url}");
        }
    }

    #[test]
    fn rejects_other_hosts() {
        for url in [
            "https://app.localhost.exemple.com/",
            "https://app.localhost@exemple.com/",
            "https://app.localhost:8080/",
            "app://localhost.exemple.com/",
            "http://app.localhost/",
            "https://exemple.com/https://app.localhost/",
            "about:blank",
        ] {
            assert!(!is_local(url), "{url}");
        }
    }

    #[test]
    fn response_carries_security_policy() {
        let response = response(b"ok");
        assert_eq!(response.headers()[CONTENT_SECURITY_POLICY], CSP);
        assert_eq!(response.body().as_ref(), b"ok");
    }
}
