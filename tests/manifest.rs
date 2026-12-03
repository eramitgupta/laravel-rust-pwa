//! `/manifest.json`, `Manifest::save` and `erag:update-manifest`.

mod common;

use common::{UPDATE_MANIFEST, write_public, written_manifest};
use erag_pwa::{
    Config, DisplayMode, DisplayOverride, FormFactor, IconPurpose, ManifestIcon, Orientation, Screenshot, Shortcut,
    TextDirection,
};
use laravel::Application;
use laravel::testing::prelude::*;

#[laravel::test(app = common::create)]
async fn serves_the_default_manifest_without_unset_members(app: Application) {
    let response = app.get("/manifest.json").await;

    response
        .assert_ok()
        .assert_header("content-type", "application/manifest+json")
        .assert_exact_json(json!({
            "id": "/",
            "name": "Laravel",
            "start_url": "/",
            "scope": "/",
            "display": "standalone",
            "theme_color": "#ce422b",
            "background_color": "#ce422b",
            "icons": [
                { "src": "/vendor/pwa/icon-192x192.png", "sizes": "192x192", "type": "image/png" },
                { "src": "/vendor/pwa/icon-512x512.png", "sizes": "512x512", "type": "image/png" },
                {
                    "src": "/vendor/pwa/icon-maskable-512x512.png",
                    "sizes": "512x512",
                    "type": "image/png",
                    "purpose": "maskable",
                },
            ],
        }));

    assert_eq!(
        response.text(),
        laravel::config().section::<Config>().manifest().to_json()
    );
}

fn with_every_setting() -> Application {
    common::configure()
        .with_envs([
            ("PWA_ID", "/?source=pwa"),
            ("PWA_NAME", "Bookings"),
            ("PWA_SHORT_NAME", "Book"),
            ("PWA_DESCRIPTION", "Book a table."),
            ("PWA_START_URL", "/app/home"),
            ("PWA_SCOPE", "/app/"),
            ("PWA_DISPLAY", "minimal-ui"),
            ("PWA_DISPLAY_OVERRIDE", "window-controls-overlay, standalone"),
            ("PWA_ORIENTATION", "portrait"),
            ("PWA_LANG", "en-US"),
            ("PWA_DIR", "ltr"),
            ("PWA_THEME_COLOR", "#111111"),
            ("PWA_BACKGROUND_COLOR", "#fafafa"),
            ("PWA_CATEGORIES", "food, lifestyle"),
        ])
        .with_config(|config, _| {
            let pwa = config.section_mut::<Config>();

            pwa.icons = vec![
                ManifestIcon::new("/images/icon-180.png", "180x180", "image/png"),
                ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/icon-512.png", "512x512", "image/png").purpose(IconPurpose::Any),
                ManifestIcon::new("/images/icon.svg", "any", "image/svg+xml"),
                ManifestIcon::new("/images/maskable-512.png", "512x512", "image/png").purpose(IconPurpose::Maskable),
                ManifestIcon::new("/images/monochrome.svg", "any", "image/svg+xml").purpose(IconPurpose::Monochrome),
            ];
            pwa.screenshots = vec![
                Screenshot::new("/images/wide.png", "1280x720", "image/png")
                    .form_factor(FormFactor::Wide)
                    .label("Tables on a desktop"),
                Screenshot::new("/images/narrow.png", "720x1280", "image/png")
                    .form_factor(FormFactor::Narrow)
                    .label("Tables on a phone"),
            ];
            pwa.shortcuts = vec![
                Shortcut::new("New booking", "/app/bookings/create")
                    .short_name("Book")
                    .description("Book a table")
                    .icon(ManifestIcon::new("/images/book-96.png", "96x96", "image/png"))
                    .icon(ManifestIcon::new("/images/book-192.png", "192x192", "image/png")),
                Shortcut::new("Bookings", "/app/bookings"),
            ];
        })
        .create()
}

#[laravel::test(app = with_every_setting)]
async fn writes_every_member_from_the_environment_and_the_config(app: Application) {
    let app_config = laravel::config();
    let config = app_config.section::<Config>();
    assert_eq!(config.display, DisplayMode::MinimalUi);
    assert_eq!(
        config.display_override,
        [DisplayOverride::WindowControlsOverlay, DisplayOverride::Standalone]
    );
    assert_eq!(config.orientation, Some(Orientation::Portrait));
    assert_eq!(config.dir, Some(TextDirection::Ltr));

    let response = app.get("/manifest.json").await;
    response.assert_ok().assert_exact_json(json!({
        "id": "/?source=pwa",
        "name": "Bookings",
        "short_name": "Book",
        "description": "Book a table.",
        "start_url": "/app/home",
        "scope": "/app/",
        "display": "minimal-ui",
        "display_override": ["window-controls-overlay", "standalone"],
        "orientation": "portrait",
        "lang": "en-US",
        "dir": "ltr",
        "theme_color": "#111111",
        "background_color": "#fafafa",
        "categories": ["food", "lifestyle"],
        "icons": [
            { "src": "/images/icon-180.png", "sizes": "180x180", "type": "image/png" },
            { "src": "/images/icon-192.png", "sizes": "192x192", "type": "image/png" },
            { "src": "/images/icon-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any" },
            { "src": "/images/icon.svg", "sizes": "any", "type": "image/svg+xml" },
            { "src": "/images/maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" },
            { "src": "/images/monochrome.svg", "sizes": "any", "type": "image/svg+xml", "purpose": "monochrome" },
        ],
        "screenshots": [
            {
                "src": "/images/wide.png",
                "sizes": "1280x720",
                "type": "image/png",
                "form_factor": "wide",
                "label": "Tables on a desktop",
            },
            {
                "src": "/images/narrow.png",
                "sizes": "720x1280",
                "type": "image/png",
                "form_factor": "narrow",
                "label": "Tables on a phone",
            },
        ],
        "shortcuts": [
            {
                "name": "New booking",
                "short_name": "Book",
                "description": "Book a table",
                "url": "/app/bookings/create",
                "icons": [
                    { "src": "/images/book-96.png", "sizes": "96x96", "type": "image/png" },
                    { "src": "/images/book-192.png", "sizes": "192x192", "type": "image/png" },
                ],
            },
            { "name": "Bookings", "url": "/app/bookings" },
        ],
    }));

    // The members keep the documented order.
    let text = response.text();
    let positions = [
        "id",
        "name",
        "short_name",
        "description",
        "start_url",
        "scope",
        "display",
        "display_override",
        "orientation",
        "lang",
        "dir",
        "theme_color",
        "background_color",
        "categories",
        "icons",
        "screenshots",
        "shortcuts",
    ]
    .map(|key| {
        text.find(&format!("\n    \"{key}\": "))
            .unwrap_or_else(|| panic!("{key} is missing"))
    });
    assert!(positions.is_sorted(), "{text}");
}

fn with_app_name() -> Application {
    common::configure()
        .with_envs([
            ("APP_NAME", "Bookings"),
            ("PWA_SHORT_NAME", ""),
            ("PWA_DESCRIPTION", "null"),
        ])
        .create()
}

#[laravel::test(app = with_app_name)]
async fn the_name_defaults_to_app_name_and_blank_settings_are_left_out(app: Application) {
    let response = app.get("/manifest.json").await;
    response.assert_ok();

    let text = response.text();
    assert!(text.contains("\"name\": \"Bookings\""), "{text}");
    for member in [
        "short_name",
        "description",
        "display_override",
        "orientation",
        "lang",
        "dir",
        "categories",
        "screenshots",
        "shortcuts",
    ] {
        assert!(!text.contains(&format!("\"{member}\"")), "{member} is in {text}");
    }
}

#[laravel::test]
fn an_unknown_keyword_stops_the_application() {
    for (variable, value, expected) in [
        (
            "PWA_DISPLAY",
            "window",
            "expected `fullscreen`, `standalone`, `minimal-ui` or `browser`",
        ),
        ("PWA_DISPLAY_OVERRIDE", "standalone,tabs", "`tabbed`"),
        ("PWA_ORIENTATION", "sideways", "`portrait-primary`"),
        ("PWA_DIR", "up", "expected `ltr`, `rtl` or `auto`"),
    ] {
        let error = common::configure()
            .with_env(variable, value)
            .try_create()
            .expect_err("the application doesn't start");
        let message = error.to_string();

        assert!(message.contains(variable), "{message}");
        assert!(message.contains(expected), "{message}");
    }
}

#[laravel::test(app = common::create)]
async fn serves_public_manifest_json_instead_when_it_exists(app: Application) {
    write_public("manifest.json", r#"{"name":"From public","short_name":"Public"}"#);

    app.get("/manifest.json")
        .await
        .assert_ok()
        .assert_header("content-type", "application/manifest+json")
        .assert_exact_json(json!({ "name": "From public", "short_name": "Public" }));
}

#[laravel::test(app = common::create)]
async fn save_writes_public_manifest_json(app: Application) -> laravel::Result<()> {
    let mut manifest = laravel::config().section::<Config>().manifest();
    manifest.name = "Bookings".to_owned();
    manifest.display = DisplayMode::Fullscreen;
    manifest.shortcuts.push(Shortcut::new("Inbox", "/inbox"));

    manifest.save().await?;

    assert_eq!(written_manifest(), manifest.to_json());
    assert!(written_manifest().starts_with("{\n    \"id\": \"/\",\n    \"name\": \"Bookings\","));

    let response = app.get("/manifest.json").await;
    response.assert_ok();
    assert_eq!(response.text(), manifest.to_json());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn save_replaces_an_existing_manifest() -> laravel::Result<()> {
    write_public("manifest.json", r#"{"name":"Old"}"#);
    let manifest = laravel::config().section::<Config>().manifest();

    manifest.save().await?;

    assert_eq!(written_manifest(), manifest.to_json());

    Ok(())
}

#[cfg(unix)]
#[laravel::test(app = common::create)]
async fn save_fails_when_the_public_directory_is_not_writable() {
    use common::public_path;
    use std::os::unix::fs::PermissionsExt;

    let public = public_path("");
    std::fs::set_permissions(&public, std::fs::Permissions::from_mode(0o555)).unwrap();

    let result = laravel::config().section::<Config>().manifest().save().await;

    std::fs::set_permissions(&public, std::fs::Permissions::from_mode(0o755)).unwrap();
    let error = result.unwrap_err();
    assert!(
        error.to_string().contains("the manifest can't be written to"),
        "unexpected error: {error}"
    );
    assert!(!public_path("manifest.json").exists());
}

#[laravel::test(app = common::create)]
async fn the_command_writes_the_configured_manifest(app: Application) {
    app.command(UPDATE_MANIFEST)
        .await
        .assert_successful()
        .assert_error_output_contains("The manifest was written to public/manifest.json.");

    assert_eq!(
        written_manifest(),
        laravel::config().section::<Config>().manifest().to_json()
    );
}
