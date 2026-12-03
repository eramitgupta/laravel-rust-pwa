//! The service worker script, served at `/sw.js`.

use crate::checks::is_site_path;
use crate::config::Config;
use crate::json;
use crate::manifest::FILE as MANIFEST_FILE;

const TEMPLATE: &str = include_str!("../resources/sw.js");

/// The URL of the offline page, which the service worker precaches.
pub(crate) const OFFLINE_URL: &str = "/offline.html";

/// The URLs the service worker caches when it installs: the offline page, the manifest, the
/// icons on this site and the configured `precache` paths, each once.
pub(crate) fn precache_urls(config: &Config) -> Vec<String> {
    let mut urls = vec![OFFLINE_URL.to_owned(), format!("/{MANIFEST_FILE}")];
    let icons = config.resolved_icons();
    let candidates = icons.iter().map(|icon| &icon.src).chain(&config.precache);

    for url in candidates {
        if is_site_path(url) && !urls.contains(url) {
            urls.push(url.clone());
        }
    }

    urls
}

/// The cache version: `PWA_CACHE_VERSION`, then a hash of the crate version, the manifest and the
/// precached URLs, so a change to any of them installs the service worker again.
pub(crate) fn cache_version(config: &Config) -> String {
    let contents = format!(
        "{}\n{}\n{}",
        env!("CARGO_PKG_VERSION"),
        config.manifest().to_json(),
        precache_urls(config).join("\n")
    );

    format!("{}-{:016x}", config.cache_version, fnv1a(contents.as_bytes()))
}

/// The service worker's script.
pub(crate) fn render(config: &Config) -> String {
    TEMPLATE
        .replace("\"__CACHE_VERSION__\"", &json::string(&cache_version(config)))
        .replace("\"__OFFLINE_URL__\"", &json::string(OFFLINE_URL))
        .replace("__PRECACHE_URLS__", &json::list(&precache_urls(config)))
}

/// The 64-bit FNV-1a hash, which stays the same across builds, platforms and Rust versions.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{IconPurpose, ManifestIcon};

    #[test]
    fn precaches_the_offline_page_the_manifest_the_icons_and_the_core_assets() {
        let config = Config {
            icons: vec![
                ManifestIcon::new("/images/app-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/app-192.png", "192x192", "image/png").purpose(IconPurpose::Monochrome),
                ManifestIcon::new("https://cdn.example.com/icon.png", "512x512", "image/png"),
                ManifestIcon::new("//cdn.example.com/icon.png", "512x512", "image/png"),
            ],
            precache: vec!["/css/app.css".to_owned(), "/offline.html".to_owned(), "/".to_owned()],
            ..Config::default()
        };

        assert_eq!(
            precache_urls(&config),
            [
                "/offline.html",
                "/manifest.json",
                "/images/app-192.png",
                "/css/app.css",
                "/"
            ]
        );
    }

    #[test]
    fn precaches_the_default_icons_without_icons_of_its_own() {
        assert_eq!(
            precache_urls(&Config::default()),
            [
                "/offline.html",
                "/manifest.json",
                "/vendor/pwa/icon-192x192.png",
                "/vendor/pwa/icon-512x512.png",
                "/vendor/pwa/icon-maskable-512x512.png"
            ]
        );
    }

    #[test]
    fn the_cache_version_changes_with_the_manifest_the_precache_and_the_setting() {
        let config = Config::default();
        let version = cache_version(&config);

        assert!(version.starts_with("v1-"), "{version}");
        assert_eq!(version.len(), "v1-".len() + 16);
        assert_eq!(cache_version(&config), version, "the version is stable");

        let renamed = Config {
            name: "Renamed".to_owned(),
            ..config.clone()
        };
        assert_ne!(cache_version(&renamed), version);

        let precached = Config {
            precache: vec!["/css/app.css".to_owned()],
            ..config.clone()
        };
        assert_ne!(cache_version(&precached), version);

        let bumped = Config {
            cache_version: "v2".to_owned(),
            ..config
        };
        assert!(cache_version(&bumped).starts_with("v2-"));
    }

    #[test]
    fn fills_in_the_template() {
        let script = render(&Config::default());

        assert!(script.contains(&format!(
            "const CACHE_VERSION = \"{}\";",
            cache_version(&Config::default())
        )));
        assert!(script.contains(r#"const OFFLINE_URL = "/offline.html";"#));
        assert!(script.contains(
            r#"const PRECACHE_URLS = ["/offline.html", "/manifest.json", "/vendor/pwa/icon-192x192.png", "/vendor/pwa/icon-512x512.png", "/vendor/pwa/icon-maskable-512x512.png"];"#
        ));
        assert!(!script.contains("__"));
    }
}
