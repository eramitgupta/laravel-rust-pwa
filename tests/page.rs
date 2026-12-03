//! The head tags and `pwa_scripts()` on an application's pages.

mod common;

use common::NONCE;
use erag_pwa::{Config, IconPurpose, ManifestIcon};
use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn adds_the_pwa_tags_to_the_head(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_head()
        .meta("theme-color", "#ce422b")
        .meta("mobile-web-app-capable", "yes")
        .meta("apple-mobile-web-app-capable", "yes")
        .meta("apple-mobile-web-app-status-bar-style", "default")
        .meta("apple-mobile-web-app-title", "Laravel")
        .link("manifest", "/manifest.json")
        .link("icon", "/vendor/pwa/icon-192x192.png")
        .link("icon", "/vendor/pwa/icon-512x512.png")
        .link("apple-touch-icon", "/vendor/pwa/icon-192x192.png");
}

#[laravel::test(app = common::create)]
async fn the_maskable_icon_is_not_a_favicon(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<link rel="icon" href="/vendor/pwa/icon-192x192.png" sizes="192x192" type="image/png">"#)
        .assert_see_html(r#"<link rel="icon" href="/vendor/pwa/icon-512x512.png" sizes="512x512" type="image/png">"#)
        .assert_dont_see_html("icon-maskable-512x512.png");
}

fn with_icons() -> Application {
    common::configure()
        .with_envs([
            ("PWA_NAME", "Bookings"),
            ("PWA_SHORT_NAME", "Book"),
            ("PWA_THEME_COLOR", "#111111"),
        ])
        .with_config(|config, _| {
            config.section_mut::<Config>().icons = vec![
                ManifestIcon::new("/images/maskable.png", "512x512", "image/png").purpose(IconPurpose::Maskable),
                ManifestIcon::new("/images/icon.svg", "any", "image/svg+xml"),
                ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/icon-180.png", "180x180", "image/png"),
                ManifestIcon::new("/images/monochrome.png", "512x512", "image/png").purpose(IconPurpose::Monochrome),
            ];
        })
        .create()
}

#[laravel::test(app = with_icons)]
async fn the_head_icons_come_from_the_configured_icons(app: Application) {
    let response = app.get("/").await;

    response
        .assert_head()
        .meta("theme-color", "#111111")
        .meta("apple-mobile-web-app-title", "Book")
        .link("icon", "/images/icon.svg")
        .link("icon", "/images/icon-192.png")
        .link("apple-touch-icon", "/images/icon-180.png");

    response
        .assert_see_html(r#"<link rel="icon" href="/images/icon.svg" sizes="any" type="image/svg+xml">"#)
        .assert_see_html(r#"<link rel="apple-touch-icon" href="/images/icon-180.png" sizes="180x180">"#)
        .assert_dont_see_html(r#"<link rel="icon" href="/images/maskable.png""#)
        .assert_dont_see_html(r#"<link rel="icon" href="/images/monochrome.png""#);
}

#[laravel::test(app = common::create)]
async fn registers_the_service_worker_for_the_scope_at_the_end_of_the_body(app: Application) {
    let response = app.get("/").await;

    response
        .assert_ok()
        .assert_see_html("const options = {\n    \"serviceWorker\": \"/sw.js\",\n    \"scope\": \"/\",")
        .assert_see_html("navigator.serviceWorker.register(options.serviceWorker, { scope: options.scope })")
        .assert_see_html("if (!window.isSecureContext) {");

    let html = response.text();
    let script = html.find("const options").expect("the script");
    assert!(
        script > html.find("<main>").unwrap(),
        "the script comes at the end of <body>"
    );
    assert!(script < html.find("</body>").unwrap());
}

fn with_a_scope() -> Application {
    common::configure()
        .with_envs([("PWA_START_URL", "/app/"), ("PWA_SCOPE", "/app/")])
        .create()
}

#[laravel::test(app = with_a_scope)]
async fn the_service_worker_registers_for_the_configured_scope(app: Application) {
    app.get("/").await.assert_see_html("\"scope\": \"/app/\"");
}

#[laravel::test(app = common::create)]
async fn shows_the_install_button_and_the_ios_hint(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<div id="pwa-install" class="pwa-install" data-mode="install" hidden>"#)
        .assert_see_html(r#"<img src="/vendor/pwa/icon-192x192.png" alt="">Install app</button>"#)
        .assert_see_html("To install this app, tap Share, then Add to Home Screen.")
        .assert_see_html(r#"window.addEventListener("beforeinstallprompt", (event) => {"#)
        .assert_see_html(r#"window.addEventListener("appinstalled", () => {"#)
        .assert_see_html("if (ios() && safari()) {");
}

#[laravel::test(app = common::create)]
async fn offers_the_update_when_a_new_version_is_ready(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<div id="pwa-update" class="pwa-update" role="status" hidden>"#)
        .assert_see_html(r#"<button type="button" class="pwa-update__reload" data-pwa-reload>Reload</button>"#)
        .assert_see_html(r#"new CustomEvent("pwa:update-ready", { detail: { registration, update } })"#)
        .assert_see_html(r#"worker.postMessage({ type: "SKIP_WAITING" });"#)
        .assert_see_html(r#"navigator.serviceWorker.addEventListener("controllerchange", () => {"#)
        .assert_see_html(r#"if (worker.state === "installed" && navigator.serviceWorker.controller) {"#);
}

fn with_everything_off() -> Application {
    common::configure()
        .with_envs([("PWA_INSTALL_BUTTON", "false"), ("PWA_UPDATE_PROMPT", "false")])
        .create()
}

#[laravel::test(app = with_everything_off)]
async fn leaves_out_the_install_button_and_the_update_bar_when_turned_off(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_dont_see_html(r#"id="pwa-install""#)
        .assert_dont_see_html(r#"id="pwa-update""#)
        .assert_dont_see_html("<style")
        // The event still fires, for an application's own update prompt.
        .assert_see_html("\"pwa:update-ready\"")
        .assert_see_html("navigator.serviceWorker.register(options.serviceWorker, { scope: options.scope })");
}

#[laravel::test(app = common::create)]
async fn the_style_and_script_carry_the_csp_nonce(app: Application) {
    app.get("/nonce")
        .await
        .assert_see_html(&format!(r#"<style nonce="{NONCE}">"#))
        .assert_see_html(&format!(r#"<script nonce="{NONCE}">"#));

    app.get("/").await.assert_dont_see_html("nonce=");
}

fn debugging() -> Application {
    common::configure().with_env("APP_DEBUG", "true").create()
}

fn not_debugging() -> Application {
    common::configure().with_env("APP_DEBUG", "false").create()
}

#[laravel::test(app = debugging)]
async fn logs_to_the_console_in_debug_mode(app: Application) {
    app.get("/").await.assert_see_html("\"debug\": true");
}

#[laravel::test(app = not_debugging)]
async fn stays_quiet_outside_debug_mode(app: Application) {
    app.get("/").await.assert_see_html("\"debug\": false");
}

#[laravel::test(app = common::create)]
async fn the_template_function_prints_scripts(app: Application) {
    let html = app.get("/").await.text();

    assert!(html.contains(&erag_pwa::scripts()));
}
