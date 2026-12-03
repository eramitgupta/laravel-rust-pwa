//! The HTML for the end of `<body>`: the install button, the update bar and the script that
//! registers the service worker.

use std::fmt::Write as _;

use crate::config::Config;
use crate::json::Object;

const STYLE: &str = include_str!("../resources/pwa.css");
const SCRIPT: &str = include_str!("../resources/pwa.js");

/// The install button, the update bar and the service worker registration, for the end of
/// `<body>`: what the `pwa_scripts()` template function prints.
///
/// - The service worker registers for the configured `scope`, only in a secure context: over
///   HTTPS, or on `localhost` during development.
/// - The install button appears when the browser fires `beforeinstallprompt` and hides once the
///   app is installed. In Safari on iPhone and iPad, which has no install prompt, a short hint
///   explains Add to Home Screen instead. `PWA_INSTALL_BUTTON=false` leaves both out.
/// - When a new version of the service worker is ready, the page fires a `pwa:update-ready`
///   event on `window`. Its `detail.update()` activates the new version and reloads the page.
///   The update bar, with its Reload button, calls it; `PWA_UPDATE_PROMPT=false` leaves the bar
///   out.
/// - With `APP_DEBUG` on, the script logs to the browser console.
///
/// When the request has a [CSP nonce](laravel::view::csp_nonce), the `<style>` and `<script>`
/// tags carry it, so a strict `Content-Security-Policy` doesn't block them.
///
/// # Panics
///
/// Panics outside the application.
#[must_use]
pub fn scripts() -> String {
    render(
        &Config::current(),
        laravel::config().app.debug,
        laravel::view::csp_nonce(),
    )
}

fn render(config: &Config, debug: bool, nonce: Option<String>) -> String {
    let nonce = nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", escape(&nonce)));
    let mut html = String::new();

    if config.install_button || config.update_prompt {
        let _ = writeln!(html, "<style{nonce}>\n{STYLE}</style>");
    }

    if config.install_button {
        let icon = escape(&config.primary_icon().unwrap_or_default());
        let _ = writeln!(
            html,
            r#"<div id="pwa-install" class="pwa-install" data-mode="install" hidden>
    <button type="button" class="pwa-install__button" data-pwa-install hidden><img src="{icon}" alt="">Install app</button>
    <p class="pwa-install__hint" data-pwa-ios hidden>To install this app, tap Share, then Add to Home Screen.</p>
    <button type="button" class="pwa-dismiss" data-pwa-dismiss aria-label="Dismiss">&times;</button>
</div>"#
        );
    }

    if config.update_prompt {
        html.push_str(
            r#"<div id="pwa-update" class="pwa-update" role="status" hidden>
    <span>A new version is available.</span>
    <button type="button" class="pwa-update__reload" data-pwa-reload>Reload</button>
    <button type="button" class="pwa-dismiss" data-pwa-dismiss aria-label="Dismiss">&times;</button>
</div>
"#,
        );
    }

    let options = Object::new(0)
        .string("serviceWorker", "/sw.js")
        .string("scope", &config.scope)
        .boolean("debug", debug)
        .finish();
    let _ = write!(
        html,
        "<script{nonce}>\n{}</script>",
        SCRIPT.replace("__OPTIONS__", &options)
    );

    html
}

/// Escape text for an HTML attribute.
fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_attribute_values() {
        assert_eq!(escape(r#"/a?b=1&c="<x>""#), "/a?b=1&amp;c=&quot;&lt;x&gt;&quot;");
    }

    #[test]
    fn writes_the_markup_the_style_and_the_script() {
        let html = render(&Config::default(), false, None);

        assert!(html.starts_with("<style>\n.pwa-install"));
        assert!(html.contains(r#"<div id="pwa-install" class="pwa-install" data-mode="install" hidden>"#));
        assert!(html.contains(r#"<img src="/vendor/pwa/icon-192x192.png" alt="">Install app"#));
        assert!(html.contains("tap Share, then Add to Home Screen"));
        assert!(html.contains(r#"<div id="pwa-update" class="pwa-update" role="status" hidden>"#));
        assert!(html.contains(
            "const options = {\n    \"serviceWorker\": \"/sw.js\",\n    \"scope\": \"/\",\n    \"debug\": false\n};"
        ));
        assert!(html.contains(r#"worker.postMessage({ type: "SKIP_WAITING" });"#));
        assert!(html.contains("\"pwa:update-ready\""));
        assert!(html.ends_with("})();\n</script>"));
        assert!(!html.contains("__OPTIONS__"));
    }

    #[test]
    fn leaves_out_what_is_turned_off() {
        let config = Config {
            install_button: false,
            update_prompt: false,
            scope: "/app/".to_owned(),
            ..Config::default()
        };
        let html = render(&config, true, Some("abc\"".to_owned()));

        assert!(html.starts_with("<script nonce=\"abc&quot;\">"));
        assert!(!html.contains("<style"));
        assert!(!html.contains("id=\"pwa-install\""));
        assert!(!html.contains("id=\"pwa-update\""));
        assert!(html.contains("\"scope\": \"/app/\""));
        assert!(html.contains("\"debug\": true"));
    }

    #[test]
    fn the_style_and_the_script_carry_the_nonce() {
        let html = render(&Config::default(), false, Some("n0nce".to_owned()));

        assert!(html.starts_with("<style nonce=\"n0nce\">"));
        assert!(html.contains("<script nonce=\"n0nce\">"));
    }
}
