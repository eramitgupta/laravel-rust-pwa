//! The checks the service provider runs at boot.

use std::fmt;

use crate::config::Config;

/// A setting that keeps the app from installing or working offline. The application doesn't
/// start until it's fixed.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvalidConfig {
    /// No icon covers these sizes, such as `512x512`, with the purpose `any`. Browsers need a
    /// 192x192 and a 512x512 icon to install the app.
    MissingIcons(Vec<&'static str>),
    /// A `PWA_PRECACHE` entry isn't a path on this site.
    PrecacheUrl(String),
    /// `start_url` isn't within `scope`.
    StartUrlOutsideScope {
        /// The configured `start_url`.
        start_url: String,
        /// The configured `scope`.
        scope: String,
    },
}

impl fmt::Display for InvalidConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingIcons(sizes) => write!(
                formatter,
                "the web app manifest has no {} icon with the purpose `any`, so browsers can't install the app. \
                 Add one to `Config::icons` in `with_config`, or leave `icons` empty to use the package's icons",
                sizes.join(" or ")
            ),
            Self::PrecacheUrl(url) => write!(
                formatter,
                "`{url}` in `PWA_PRECACHE` isn't a path on this site. Precached URLs start with `/`, such as `/css/app.css`"
            ),
            Self::StartUrlOutsideScope { start_url, scope } => write!(
                formatter,
                "the start URL `{start_url}` isn't within the scope `{scope}`, so browsers ignore the scope. \
                 Change `PWA_START_URL` or `PWA_SCOPE`"
            ),
        }
    }
}

impl std::error::Error for InvalidConfig {}

/// The app has no maskable icon. It still installs, but Android shows its icon shrunk inside a
/// white circle, so the provider reports this at boot and the application starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoMaskableIcon;

impl fmt::Display for NoMaskableIcon {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "the web app manifest has no maskable icon, so Android shows the app's icon shrunk inside a white \
             circle. Add one with `.purpose(IconPurpose::Maskable)`",
        )
    }
}

impl std::error::Error for NoMaskableIcon {}

/// Check the settings: an error stops the application, a warning is reported.
pub(crate) fn check(config: &Config) -> Result<Option<NoMaskableIcon>, InvalidConfig> {
    let icons = config.resolved_icons();

    let missing: Vec<&'static str> = ["192x192", "512x512"]
        .into_iter()
        .filter(|size| !icons.iter().any(|icon| icon.is_any() && icon.covers(size)))
        .collect();
    if !missing.is_empty() {
        return Err(InvalidConfig::MissingIcons(missing));
    }

    if let Some(url) = config.precache.iter().find(|url| !is_site_path(url)) {
        return Err(InvalidConfig::PrecacheUrl(url.clone()));
    }

    if is_site_path(&config.start_url) && is_site_path(&config.scope) && !config.start_url.starts_with(&config.scope) {
        return Err(InvalidConfig::StartUrlOutsideScope {
            start_url: config.start_url.clone(),
            scope: config.scope.clone(),
        });
    }

    let maskable = icons
        .iter()
        .any(|icon| icon.purpose == Some(crate::IconPurpose::Maskable));
    Ok((!maskable).then_some(NoMaskableIcon))
}

/// Whether `url` is a path on this site, such as `/css/app.css`.
pub(crate) fn is_site_path(url: &str) -> bool {
    url.starts_with('/') && !url.starts_with("//")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IconPurpose, ManifestIcon};

    fn with_icons(icons: Vec<ManifestIcon>) -> Config {
        Config {
            icons,
            ..Config::default()
        }
    }

    #[test]
    fn the_default_icons_pass() {
        assert_eq!(check(&Config::default()), Ok(None));
    }

    #[test]
    fn needs_192_and_512_icons_shown_as_they_are() {
        let only_192 = with_icons(vec![ManifestIcon::new("/a.png", "192x192", "image/png")]);
        assert_eq!(check(&only_192), Err(InvalidConfig::MissingIcons(vec!["512x512"])));

        let maskable_only = with_icons(vec![
            ManifestIcon::new("/m.png", "192x192 512x512", "image/png").purpose(IconPurpose::Maskable),
        ]);
        assert_eq!(
            check(&maskable_only),
            Err(InvalidConfig::MissingIcons(vec!["192x192", "512x512"]))
        );

        let svg = with_icons(vec![ManifestIcon::new("/a.svg", "any", "image/svg+xml")]);
        assert_eq!(check(&svg), Ok(Some(NoMaskableIcon)));
    }

    #[test]
    fn warns_without_a_maskable_icon() {
        let config = with_icons(vec![
            ManifestIcon::new("/a.png", "192x192", "image/png"),
            ManifestIcon::new("/b.png", "512x512", "image/png").purpose(IconPurpose::Any),
            ManifestIcon::new("/c.png", "512x512", "image/png").purpose(IconPurpose::Monochrome),
        ]);
        assert_eq!(check(&config), Ok(Some(NoMaskableIcon)));
    }

    #[test]
    fn precached_urls_are_paths_on_this_site() {
        for url in [
            "https://cdn.example.com/app.css",
            "//cdn.example.com/app.css",
            "css/app.css",
        ] {
            let config = Config {
                precache: vec!["/js/app.js".to_owned(), url.to_owned()],
                ..Config::default()
            };
            assert_eq!(check(&config), Err(InvalidConfig::PrecacheUrl(url.to_owned())));
        }
    }

    #[test]
    fn the_start_url_is_within_the_scope() {
        let config = Config {
            start_url: "/home".to_owned(),
            scope: "/app/".to_owned(),
            ..Config::default()
        };
        let error = check(&config).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("the start URL `/home` isn't within the scope `/app/`")
        );

        let inside = Config {
            start_url: "/app/home".to_owned(),
            scope: "/app/".to_owned(),
            ..Config::default()
        };
        assert_eq!(check(&inside), Ok(None));
    }
}
