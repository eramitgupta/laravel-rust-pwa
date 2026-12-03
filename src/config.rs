use std::borrow::Cow;
use std::str::FromStr;

use laravel::config::{Env, Section};

use crate::manifest::{
    DisplayMode, DisplayOverride, IconPurpose, Manifest, ManifestIcon, Orientation, ParseValueError, Screenshot,
    Shortcut, TextDirection,
};

/// The package's settings: the web app manifest, the service worker and the page script.
///
/// The manifest's text settings read `PWA_*` environment variables. Icons, screenshots and
/// shortcuts are set in `with_config`, and their files go in `public/`:
///
/// ```
/// use erag_pwa::{Config, FormFactor, IconPurpose, ManifestIcon, Screenshot, Shortcut};
/// use laravel::Application;
///
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(erag_pwa::PwaServiceProvider);
///     })
///     .with_config(|config, _| {
///         let pwa = config.section_mut::<Config>();
///
///         pwa.icons = vec![
///             ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
///             ManifestIcon::new("/images/icon-512.png", "512x512", "image/png"),
///             ManifestIcon::new("/images/icon-maskable.png", "512x512", "image/png").purpose(IconPurpose::Maskable),
///         ];
///         pwa.screenshots.push(
///             Screenshot::new("/images/screenshot-narrow.png", "720x1280", "image/png")
///                 .form_factor(FormFactor::Narrow)
///                 .label("The home screen"),
///         );
///         pwa.shortcuts.push(Shortcut::new("Inbox", "/inbox"));
///     })
///     # ;
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Section)]
pub struct Config {
    /// The manifest's `id`, which identifies the installed app.
    #[env("PWA_ID", default = "/")]
    pub id: String,
    /// The manifest's `name`, also the Apple web app title when there's no `short_name`.
    /// Defaults to `APP_NAME`.
    #[env("PWA_NAME", "APP_NAME", default = "Laravel")]
    pub name: String,
    /// The manifest's `short_name`, shown under the app's icon.
    #[env("PWA_SHORT_NAME")]
    pub short_name: Option<String>,
    /// The manifest's `description`.
    #[env("PWA_DESCRIPTION")]
    pub description: Option<String>,
    /// The manifest's `start_url`, the page the installed app opens. It must be within `scope`.
    #[env("PWA_START_URL", default = "/")]
    pub start_url: String,
    /// The manifest's `scope`, the pages that belong to the app and that the service worker
    /// controls.
    #[env("PWA_SCOPE", default = "/")]
    pub scope: String,
    /// The manifest's `display`.
    #[env("PWA_DISPLAY", default = DisplayMode::Standalone)]
    pub display: DisplayMode,
    /// The manifest's `display_override`, comma-separated in `PWA_DISPLAY_OVERRIDE`.
    #[env(with = display_override_from_env)]
    pub display_override: Vec<DisplayOverride>,
    /// The manifest's `orientation`.
    #[env("PWA_ORIENTATION")]
    pub orientation: Option<Orientation>,
    /// The manifest's `lang`, such as `en-US`.
    #[env("PWA_LANG")]
    pub lang: Option<String>,
    /// The manifest's `dir`.
    #[env("PWA_DIR")]
    pub dir: Option<TextDirection>,
    /// The manifest's `theme_color`, also the page's `theme-color`.
    #[env("PWA_THEME_COLOR", default = "#ce422b")]
    pub theme_color: String,
    /// The manifest's `background_color`, for the splash screen.
    #[env("PWA_BACKGROUND_COLOR", default = "#ce422b")]
    pub background_color: String,
    /// The manifest's `categories`, comma-separated in `PWA_CATEGORIES`.
    #[env("PWA_CATEGORIES", separator = ",")]
    pub categories: Vec<String>,
    /// The manifest's `icons`, also the page's favicons and Apple touch icon. When it's empty,
    /// the package's [default icons](default_icons) take its place.
    pub icons: Vec<ManifestIcon>,
    /// The manifest's `screenshots`.
    pub screenshots: Vec<Screenshot>,
    /// The manifest's `shortcuts`.
    pub shortcuts: Vec<Shortcut>,
    /// Paths on this site the service worker caches when it installs, such as `/css/app.css`,
    /// comma-separated in `PWA_PRECACHE`. The offline page, the manifest and the icons are always
    /// cached. Every path must load, or the service worker doesn't install.
    #[env("PWA_PRECACHE", separator = ",")]
    pub precache: Vec<String>,
    /// Part of the service worker's cache names. Change it to drop every cached file, such as
    /// after changing the offline page or an icon file.
    #[env("PWA_CACHE_VERSION", default = "v1")]
    pub cache_version: String,
    /// Whether the install button appears.
    #[env("PWA_INSTALL_BUTTON", default = true)]
    pub install_button: bool,
    /// Whether a "new version" bar with a Reload button appears when an update is ready. The
    /// `pwa:update-ready` event fires either way.
    #[env("PWA_UPDATE_PROMPT", default = true)]
    pub update_prompt: bool,
}

/// The package's default icons, served at `/vendor/pwa/`: 192 and 512 pixels, and a maskable
/// 512-pixel icon. A file with the same name in `public/vendor/pwa/` replaces one.
#[must_use]
pub fn default_icons() -> Vec<ManifestIcon> {
    vec![
        ManifestIcon::new("/vendor/pwa/icon-192x192.png", "192x192", "image/png"),
        ManifestIcon::new("/vendor/pwa/icon-512x512.png", "512x512", "image/png"),
        ManifestIcon::new("/vendor/pwa/icon-maskable-512x512.png", "512x512", "image/png")
            .purpose(IconPurpose::Maskable),
    ]
}

impl Config {
    /// The current application's settings.
    pub(crate) fn current() -> Self {
        laravel::config().get::<Self>().cloned().unwrap_or_default()
    }

    /// The icons the app uses: `icons`, or the default icons when it's empty.
    #[must_use]
    pub fn resolved_icons(&self) -> Cow<'_, [ManifestIcon]> {
        if self.icons.is_empty() {
            Cow::Owned(default_icons())
        } else {
            Cow::Borrowed(&self.icons)
        }
    }

    /// The URL of the first icon shown as it is, or of the first icon: the install button's
    /// image.
    pub(crate) fn primary_icon(&self) -> Option<String> {
        let icons = self.resolved_icons();
        icons
            .iter()
            .find(|icon| icon.is_any())
            .or_else(|| icons.first())
            .map(|icon| icon.src.clone())
    }

    /// The web app manifest these settings describe.
    #[must_use]
    pub fn manifest(&self) -> Manifest {
        Manifest {
            id: self.id.clone(),
            name: self.name.clone(),
            short_name: self.short_name.clone(),
            description: self.description.clone(),
            start_url: self.start_url.clone(),
            scope: self.scope.clone(),
            display: self.display,
            display_override: self.display_override.clone(),
            orientation: self.orientation,
            lang: self.lang.clone(),
            dir: self.dir,
            theme_color: self.theme_color.clone(),
            background_color: self.background_color.clone(),
            categories: self.categories.clone(),
            icons: self.resolved_icons().into_owned(),
            screenshots: self.screenshots.clone(),
            shortcuts: self.shortcuts.clone(),
        }
    }
}

fn display_override_from_env(env: &Env) -> Option<Vec<DisplayOverride>> {
    env.get::<List<DisplayOverride>>("PWA_DISPLAY_OVERRIDE")
        .map(|list| list.0)
}

/// A comma-separated list of keywords in an environment variable.
struct List<T>(Vec<T>);

impl<T: FromStr<Err = ParseValueError>> FromStr for List<T> {
    type Err = ParseValueError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value
            .split(',')
            .filter(|item| !item.trim().is_empty())
            .map(str::parse)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_default_icons_only_without_icons_of_its_own() {
        let config = Config::default();
        assert_eq!(config.resolved_icons().as_ref(), default_icons().as_slice());
        assert_eq!(config.primary_icon().as_deref(), Some("/vendor/pwa/icon-192x192.png"));

        let own = Config {
            icons: vec![
                ManifestIcon::new("/m.png", "512x512", "image/png").purpose(IconPurpose::Maskable),
                ManifestIcon::new("/a.png", "192x192", "image/png"),
            ],
            ..Config::default()
        };
        assert_eq!(own.resolved_icons().len(), 2);
        assert_eq!(own.primary_icon().as_deref(), Some("/a.png"));
        assert_eq!(own.manifest().icons, own.icons);
    }

    #[test]
    fn reads_keyword_lists() {
        let List(modes) = "window-controls-overlay, standalone,"
            .parse::<List<DisplayOverride>>()
            .unwrap();
        assert_eq!(
            modes,
            [DisplayOverride::WindowControlsOverlay, DisplayOverride::Standalone]
        );
        assert!("standalone,window".parse::<List<DisplayOverride>>().is_err());
    }
}
