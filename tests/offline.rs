//! `/sw.js`, `/offline.html` and the icons.

mod common;

use common::{package_file, write_public, write_view};
use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn serves_the_service_worker_from_the_root(app: Application) {
    let response = app.get("/sw.js").await;

    response
        .assert_ok()
        .assert_header("content-type", "text/javascript")
        .assert_header("cache-control", "no-cache")
        .assert_see_html(r#"const OFFLINE_URL = "/offline.html";"#)
        .assert_see_html(r#"const PRECACHE_URLS = ["/offline.html", "/manifest.json", "/vendor/pwa/icon-192x192.png", "/vendor/pwa/icon-512x512.png", "/vendor/pwa/icon-maskable-512x512.png"];"#)
        .assert_see_html(r#"const CACHE_VERSION = "v1-"#);

    assert!(!response.text().contains("__"), "every placeholder is filled in");
}

#[laravel::test(app = common::create)]
async fn the_service_worker_follows_the_caching_strategies(app: Application) {
    app.get("/sw.js")
        .await
        // Versioned caches, with the old ones deleted when the new worker activates.
        .assert_see_html("const PRECACHE = `${CACHE_PREFIX}precache-${CACHE_VERSION}`;")
        .assert_see_html("const RUNTIME = `${CACHE_PREFIX}runtime-${CACHE_VERSION}`;")
        .assert_see_html(r#"cache.addAll(PRECACHE_URLS.map((url) => new Request(url, { cache: "reload" })))"#)
        .assert_see_html("caches.delete(key)")
        .assert_see_html("await self.clients.claim();")
        // A new version waits until the page asks it to take over.
        .assert_see_html(r#"if (event.data && event.data.type === "SKIP_WAITING") {"#)
        // Pages from the network first, with the offline page as the fallback.
        .assert_see_html(r#"request.mode === "navigate""#)
        .assert_see_html("(await event.preloadResponse) || (await fetch(event.request))")
        .assert_see_html("caches.match(OFFLINE_URL)")
        // Static assets from the cache first. Offline, one that isn't cached fails without an
        // uncaught error.
        .assert_see_html(r#"["style", "script", "image", "font", "manifest"]"#)
        .assert_see_html("const cached = await caches.match(event.request);")
        .assert_see_html(
            "    try {\n        response = await fetch(event.request);\n    } catch {\n        return Response.error();\n    }",
        );
}

#[laravel::test(app = common::create)]
async fn the_new_service_worker_waits_for_the_page(app: Application) {
    let script = app.get("/sw.js").await.text();
    let install = script
        .find(r#"self.addEventListener("install""#)
        .expect("the install handler");
    let message = script
        .find(r#"self.addEventListener("message""#)
        .expect("the message handler");

    assert_eq!(script.matches("self.skipWaiting()").count(), 1, "{script}");
    assert!(
        script.find("self.skipWaiting()").unwrap() > message,
        "only the page's message skips waiting"
    );
    assert!(install < message);
}

fn with_core_assets() -> Application {
    common::configure()
        .with_env("PWA_PRECACHE", "/, /css/app.css,/js/app.js")
        .create()
}

#[laravel::test(app = with_core_assets)]
async fn precaches_the_core_assets(app: Application) {
    app.get("/sw.js").await.assert_see_html(
        r#"const PRECACHE_URLS = ["/offline.html", "/manifest.json", "/vendor/pwa/icon-192x192.png", "/vendor/pwa/icon-512x512.png", "/vendor/pwa/icon-maskable-512x512.png", "/", "/css/app.css", "/js/app.js"];"#,
    );
}

fn with_a_cache_version() -> Application {
    common::configure().with_env("PWA_CACHE_VERSION", "2026-12").create()
}

#[laravel::test(app = with_a_cache_version)]
async fn the_cache_version_starts_with_the_setting(app: Application) {
    app.get("/sw.js")
        .await
        .assert_see_html(r#"const CACHE_VERSION = "2026-12-"#);
}

#[laravel::test(app = common::create)]
async fn serves_the_offline_page(app: Application) {
    app.get("/offline.html")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_view_is("pwa::offline")
        .assert_see_html("<title>You're offline · Laravel</title>")
        // The main icon, which the service worker precaches, so the tab shows it offline.
        .assert_see_html(r#"<link rel="icon" href="/vendor/pwa/icon-192x192.png">"#)
        .assert_see_html(r##"<meta name="theme-color" content="#ce422b">"##)
        .assert_see_html(r##"<body data-accent="#ce422b">"##)
        .assert_see_html("<h1>You're offline</h1>")
        .assert_see("Check your internet connection")
        .assert_see_html("<button type=\"button\" data-retry>Try again</button>")
        .assert_see_html("<footer>Laravel</footer>")
        // Without a CSP nonce, the tags have no nonce attribute.
        .assert_see_html("<style>")
        .assert_see_html("<script>");
}

#[laravel::test(app = common::create)]
async fn the_offline_page_animates_and_reloads_once_back_online(app: Application) {
    app.get("/offline.html")
        .await
        // The connecting loader, with a status that says when the connection is back.
        .assert_see_html(r#"<svg class="loader" viewBox="0 0 260 72" aria-hidden="true">"#)
        .assert_see_html(r#"<p class="status" role="status">"#)
        .assert_see_html("<span data-status>Waiting for a connection</span>")
        // The signal rings, drawn on a 2D canvas, still for users who prefer less motion.
        .assert_see_html(r#"<canvas aria-hidden="true"></canvas>"#)
        .assert_see_html(r#"const context = canvas.getContext("2d");"#)
        .assert_see_html(r#"window.matchMedia("(prefers-reduced-motion: reduce)").matches"#)
        .assert_see_html("window.requestAnimationFrame(frame);")
        // Back online: the page loads again by itself.
        .assert_see_html(r#"window.addEventListener("online", () => {"#)
        .assert_see_html("window.setTimeout(reload, 600);");
}

fn with_a_name_and_a_theme_color() -> Application {
    common::configure()
        .with_envs([("PWA_NAME", "Bookings & Co"), ("PWA_THEME_COLOR", "#0f766e")])
        .create()
}

#[laravel::test(app = with_a_name_and_a_theme_color)]
async fn the_offline_page_shows_the_app_name_in_its_theme_color(app: Application) {
    app.get("/offline.html")
        .await
        .assert_see_html("<title>You're offline · Bookings &amp; Co</title>")
        .assert_see_html(r##"<body data-accent="#0f766e">"##)
        .assert_see_html("<footer>Bookings &amp; Co</footer>");
}

#[laravel::test(app = common::create)]
async fn the_application_can_override_the_offline_page(app: Application) {
    write_view("vendor/pwa/offline.html", "<h1>No connection, {{ name | upper }}</h1>");

    app.get("/offline.html")
        .await
        .assert_ok()
        .assert_see_html("<h1>No connection, LARAVEL</h1>")
        .assert_dont_see("Check your internet connection");
}

#[laravel::test(app = common::create)]
async fn serves_the_default_icons(app: Application) {
    for file in ["icon-192x192.png", "icon-512x512.png", "icon-maskable-512x512.png"] {
        let response = app.get(format!("/vendor/pwa/{file}")).await;

        response.assert_ok().assert_header("content-type", "image/png");
        assert_eq!(
            response.text(),
            String::from_utf8_lossy(&package_file(&format!("resources/icons/{file}"))),
            "{file}"
        );
    }
}

#[laravel::test(app = common::create)]
async fn icons_in_public_vendor_pwa_replace_the_defaults(app: Application) {
    write_public("vendor/pwa/icon-192x192.png", b"\x89PNG own icon");

    let response = app.get("/vendor/pwa/icon-192x192.png").await;

    response.assert_ok().assert_header("content-type", "image/png");
    assert_eq!(response.text(), "\u{fffd}PNG own icon");
}

#[laravel::test(app = common::create)]
async fn unknown_icons_are_not_found(app: Application) {
    app.get("/vendor/pwa/missing.png").await.assert_not_found();
}
