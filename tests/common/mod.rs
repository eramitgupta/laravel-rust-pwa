//! Shared test helpers, in the package guide's shape: `configure()` and `create()` build the test
//! application. Each application gets a temporary base path, so a test's `public/` and
//! `resources/views/` files are its own.

#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::view::{View, data, use_csp_nonce, view};

pub const UPDATE_MANIFEST: &str = "erag:update-manifest";
pub const NONCE: &str = "test-nonce";

/// A page that prints the head and the package's scripts, as an application's layout does.
const PAGE: &str = "<!DOCTYPE html>
<html>
<head>
{{ head() }}
</head>
<body>
<main>Home</main>
{{ pwa_scripts() }}
</body>
</html>
";

/// The test's base path, deleted when the application that owns it is dropped.
#[derive(Debug)]
pub struct BasePath(PathBuf);

impl BasePath {
    fn new() -> Self {
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "laravel-rust-pwa-{}-{nanos}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("create the base path");
        Self(path)
    }
}

impl Drop for BasePath {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The test application, on a temporary base path with an empty `public/` directory and a page at
/// `/` (and at `/nonce`, with a CSP nonce) that prints the head and `pwa_scripts()`. Add
/// `.with_envs(..)` or `.with_config(..)` for a test that needs other settings.
pub fn configure() -> ApplicationBuilder {
    let base = BasePath::new();
    fs::create_dir(base.0.join("public")).expect("create public/");
    write(&base.0.join("resources/views/page.html"), PAGE);
    let path = base.0.clone();

    Application::configure()
        .for_testing(path)
        .with_env("APP_URL", "http://localhost")
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_services(move |services| {
            services.instance(base);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", page);
                route.get("/nonce", page_with_nonce);
            });
        })
}

#[must_use]
pub fn create() -> Application {
    configure().create()
}

async fn page() -> View {
    view("page", data! {})
}

async fn page_with_nonce() -> View {
    use_csp_nonce(NONCE);
    view("page", data! {})
}

/// A file in the current application's `public/` directory.
pub fn public_path(path: &str) -> PathBuf {
    laravel::config().app.public_path(path)
}

/// Write a file into the current application's `public/` directory.
pub fn write_public(path: &str, contents: impl AsRef<[u8]>) {
    write(&public_path(path), contents);
}

/// Write a view into the current application's `resources/views/` directory.
pub fn write_view(path: &str, contents: &str) {
    write(&laravel::config().app.resource_path("views").join(path), contents);
}

fn write(path: &Path, contents: impl AsRef<[u8]>) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create the parent directory");
    }
    fs::write(path, contents).expect("write the file");
}

/// The manifest written to `public/manifest.json`.
pub fn written_manifest() -> String {
    fs::read_to_string(public_path("manifest.json")).expect("public/manifest.json exists")
}

/// One of the package's own files, such as `resources/icons/icon-192x192.png`.
pub fn package_file(path: &str) -> Vec<u8> {
    fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).expect("the package file exists")
}
