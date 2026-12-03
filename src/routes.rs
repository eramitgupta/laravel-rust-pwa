//! The package's route handlers. They're registered without a middleware group, at the site root,
//! so the service worker's scope covers the whole application. Link to them with
//! `route!(erag_pwa::routes::manifest)`.

use laravel::config::Section;
use laravel::http::{File, IntoResponse, Response};
use laravel::view::{View, data, view};

use crate::config::Config;
use crate::manifest::{self, MEDIA_TYPE};
use crate::service_worker;

/// `GET /manifest.json`: `public/manifest.json` when it exists, written by
/// [`Manifest::save`](crate::Manifest::save) or `erag:update-manifest`, otherwise the manifest
/// the settings describe.
pub async fn manifest(config: Section<Config>) -> Response {
    let file = manifest::public_path(manifest::FILE);

    if file.is_file() {
        return File::new(file).content_type(MEDIA_TYPE).into_response();
    }

    config.manifest().to_json().with_header("content-type", MEDIA_TYPE)
}

/// `GET /sw.js`: the service worker. It precaches the offline page, the manifest and the icons,
/// loads pages from the network first and static assets from the cache first. Browsers don't
/// cache the script, so a new version installs on the next visit.
pub async fn service_worker(config: Section<Config>) -> Response {
    service_worker::render(&config).with_headers([("content-type", "text/javascript"), ("cache-control", "no-cache")])
}

/// `GET /offline.html`: the `pwa::offline` view, which the service worker shows when a page can't
/// load. It gets the app's `name`, `theme_color` and `icon`, the URL of the main icon, which the
/// service worker precaches. Override it with `resources/views/vendor/pwa/offline.html`.
pub async fn offline(config: Section<Config>) -> View {
    view(
        "pwa::offline",
        data! {
            name => config.name.clone(),
            theme_color => config.theme_color.clone(),
            icon => config.primary_icon(),
        },
    )
}
