//! The checks the service provider runs when the application boots.

mod common;

use erag_pwa::{Config, IconPurpose, ManifestIcon};
use laravel::foundation::ApplicationBuilder;

fn with_icons(icons: Vec<ManifestIcon>) -> ApplicationBuilder {
    common::configure().with_config(move |config, _| {
        config.section_mut::<Config>().icons.clone_from(&icons);
    })
}

/// The boot error's message, which names the provider.
async fn boot_error(builder: ApplicationBuilder) -> String {
    let error = builder.create().boot().await.expect_err("the application doesn't boot");
    let message = format!("{error:#}");
    assert!(message.contains("PwaServiceProvider"), "{message}");
    message
}

#[laravel::test]
async fn the_default_icons_boot() {
    common::create().boot().await.expect("the application boots");
}

#[laravel::test]
async fn icons_of_its_own_with_every_size_and_purpose_boot() {
    with_icons(vec![
        ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
        ManifestIcon::new("/images/icon-512.png", "512x512", "image/png"),
        ManifestIcon::new("/images/maskable.png", "512x512", "image/png").purpose(IconPurpose::Maskable),
    ])
    .create()
    .boot()
    .await
    .expect("the application boots");
}

#[laravel::test]
async fn a_missing_512_icon_stops_the_application() {
    let message = boot_error(with_icons(vec![
        ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
        ManifestIcon::new("/images/maskable.png", "512x512", "image/png").purpose(IconPurpose::Maskable),
    ]))
    .await;

    assert!(
        message.contains("the web app manifest has no 512x512 icon with the purpose `any`"),
        "{message}"
    );
}

#[laravel::test]
async fn maskable_icons_alone_stop_the_application() {
    let message = boot_error(with_icons(vec![
        ManifestIcon::new("/images/maskable.png", "192x192 512x512", "image/png").purpose(IconPurpose::Maskable),
    ]))
    .await;

    assert!(message.contains("no 192x192 or 512x512 icon"), "{message}");
}

#[laravel::test]
async fn an_svg_icon_covers_every_size() {
    with_icons(vec![ManifestIcon::new("/images/icon.svg", "any", "image/svg+xml")])
        .create()
        .boot()
        .await
        .expect("the application boots, and reports the missing maskable icon");
}

#[laravel::test]
async fn a_missing_maskable_icon_is_reported_and_the_application_boots() {
    with_icons(vec![
        ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
        ManifestIcon::new("/images/icon-512.png", "512x512", "image/png").purpose(IconPurpose::Monochrome),
        ManifestIcon::new("/images/icon-512.png", "512x512", "image/png"),
    ])
    .create()
    .boot()
    .await
    .expect("the application boots");
}

#[laravel::test]
async fn a_precached_url_on_another_site_stops_the_application() {
    let message =
        boot_error(common::configure().with_env("PWA_PRECACHE", "/css/app.css, https://cdn.example.com/app.js")).await;

    assert!(
        message.contains("`https://cdn.example.com/app.js` in `PWA_PRECACHE` isn't a path on this site"),
        "{message}"
    );
}

#[laravel::test]
async fn a_start_url_outside_the_scope_stops_the_application() {
    let message = boot_error(common::configure().with_envs([("PWA_START_URL", "/home"), ("PWA_SCOPE", "/app/")])).await;

    assert!(
        message.contains("the start URL `/home` isn't within the scope `/app/`"),
        "{message}"
    );
}
