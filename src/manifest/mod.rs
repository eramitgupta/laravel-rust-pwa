//! The web app manifest: its typed members, its JSON and `public/manifest.json`.

mod images;
mod keywords;

use std::path::PathBuf;

use laravel::ErrorContext as _;
use laravel::config::filesystems::LocalDisk;
use laravel::storage;

pub use self::images::{ManifestIcon, Screenshot, Shortcut};
pub use self::keywords::{
    DisplayMode, DisplayOverride, FormFactor, IconPurpose, Orientation, ParseValueError, TextDirection,
};
use crate::json::Object;

/// The manifest's file name, at the site root and in `public/`.
pub(crate) const FILE: &str = "manifest.json";

/// The manifest's media type.
pub(crate) const MEDIA_TYPE: &str = "application/manifest+json";

/// A web app manifest, which tells browsers how to install and show the application.
///
/// [`Config::manifest`](crate::Config::manifest) builds it from the settings, and
/// `/manifest.json` serves it. Optional members that aren't set, and empty lists, are left out
/// of the JSON. To keep a manifest of your own, change it and [`save`](Self::save) it:
///
/// ```
/// use erag_pwa::Config;
///
/// async fn rename_the_app() -> laravel::Result<()> {
///     let mut manifest = laravel::config().section::<Config>().manifest();
///     manifest.name = "Bookings".to_owned();
///     manifest.short_name = Some("Book".to_owned());
///
///     manifest.save().await
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// The `id`, which identifies the installed app.
    pub id: String,
    /// The `name`, shown when the app is installed and launched.
    pub name: String,
    /// The `short_name`, shown under the app's icon.
    pub short_name: Option<String>,
    /// The `description`.
    pub description: Option<String>,
    /// The `start_url`, the page the installed app opens.
    pub start_url: String,
    /// The `scope`, the pages that belong to the app.
    pub scope: String,
    /// The `display`: how the installed app is shown.
    pub display: DisplayMode,
    /// The `display_override`: display modes to try, in order, before `display`.
    pub display_override: Vec<DisplayOverride>,
    /// The `orientation`.
    pub orientation: Option<Orientation>,
    /// The `lang`, the language of the manifest's text, such as `en-US`.
    pub lang: Option<String>,
    /// The `dir`, the direction of the manifest's text.
    pub dir: Option<TextDirection>,
    /// The `theme_color`, for the browser's toolbar.
    pub theme_color: String,
    /// The `background_color`, for the splash screen.
    pub background_color: String,
    /// The `categories`, such as `business` or `productivity`.
    pub categories: Vec<String>,
    /// The `icons`.
    pub icons: Vec<ManifestIcon>,
    /// The `screenshots`, for a richer install dialog.
    pub screenshots: Vec<Screenshot>,
    /// The `shortcuts`, the pages the app's icon menu opens directly.
    pub shortcuts: Vec<Shortcut>,
}

impl Manifest {
    /// The manifest as JSON, indented with four spaces, its members in the order of the fields.
    #[must_use]
    pub fn to_json(&self) -> String {
        let display_override: Vec<&str> = self.display_override.iter().map(|mode| mode.as_str()).collect();

        Object::new(0)
            .string("id", &self.id)
            .string("name", &self.name)
            .optional("short_name", self.short_name.as_deref())
            .optional("description", self.description.as_deref())
            .string("start_url", &self.start_url)
            .string("scope", &self.scope)
            .string("display", self.display.as_str())
            .list("display_override", &display_override)
            .optional("orientation", self.orientation.map(Orientation::as_str))
            .optional("lang", self.lang.as_deref())
            .optional("dir", self.dir.map(TextDirection::as_str))
            .string("theme_color", &self.theme_color)
            .string("background_color", &self.background_color)
            .list("categories", &self.categories)
            .objects("icons", &self.icons, ManifestIcon::to_json)
            .objects("screenshots", &self.screenshots, Screenshot::to_json)
            .objects("shortcuts", &self.shortcuts, Shortcut::to_json)
            .finish()
    }

    /// Write the manifest to `public/manifest.json`, replacing the file. `/manifest.json` then
    /// serves that file instead of the configured manifest, until the file is deleted.
    ///
    /// # Errors
    ///
    /// Fails when the file can't be written, such as when the `public` directory isn't writable.
    ///
    /// # Panics
    ///
    /// Panics outside the application.
    pub async fn save(&self) -> laravel::Result<()> {
        let public = public_path("");

        storage::build(LocalDisk::new(&public))?
            .put(FILE, self.to_json())
            .await
            .with_context(|| format!("the manifest can't be written to `{}`", public.join(FILE).display()))
    }
}

/// A file in the application's `public` directory.
pub(crate) fn public_path(name: &str) -> PathBuf {
    laravel::config().app.public_path(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn writes_the_default_manifest_without_unset_members() {
        assert_eq!(
            Config::default().manifest().to_json(),
            r##"{
    "id": "/",
    "name": "Laravel",
    "start_url": "/",
    "scope": "/",
    "display": "standalone",
    "theme_color": "#ce422b",
    "background_color": "#ce422b",
    "icons": [
        {
            "src": "/vendor/pwa/icon-192x192.png",
            "sizes": "192x192",
            "type": "image/png"
        },
        {
            "src": "/vendor/pwa/icon-512x512.png",
            "sizes": "512x512",
            "type": "image/png"
        },
        {
            "src": "/vendor/pwa/icon-maskable-512x512.png",
            "sizes": "512x512",
            "type": "image/png",
            "purpose": "maskable"
        }
    ]
}"##
        );
    }

    #[test]
    fn writes_every_member_in_order() {
        let manifest = Manifest {
            id: "/?app".to_owned(),
            name: "Bookings".to_owned(),
            short_name: Some("Book".to_owned()),
            description: Some("Book a table.".to_owned()),
            start_url: "/home".to_owned(),
            scope: "/".to_owned(),
            display: DisplayMode::Standalone,
            display_override: vec![DisplayOverride::WindowControlsOverlay, DisplayOverride::MinimalUi],
            orientation: Some(Orientation::Portrait),
            lang: Some("en-US".to_owned()),
            dir: Some(TextDirection::Ltr),
            theme_color: "#111111".to_owned(),
            background_color: "#fafafa".to_owned(),
            categories: vec!["food".to_owned(), "lifestyle".to_owned()],
            icons: vec![ManifestIcon::new("/i.png", "192x192", "image/png").purpose(IconPurpose::Monochrome)],
            screenshots: vec![
                Screenshot::new("/wide.png", "1280x720", "image/png")
                    .form_factor(FormFactor::Wide)
                    .label("Tables"),
            ],
            shortcuts: vec![
                Shortcut::new("New booking", "/book")
                    .short_name("Book")
                    .description("Book a table")
                    .icon(ManifestIcon::new("/book.png", "96x96", "image/png")),
            ],
        };

        assert_eq!(
            manifest.to_json(),
            r##"{
    "id": "/?app",
    "name": "Bookings",
    "short_name": "Book",
    "description": "Book a table.",
    "start_url": "/home",
    "scope": "/",
    "display": "standalone",
    "display_override": ["window-controls-overlay", "minimal-ui"],
    "orientation": "portrait",
    "lang": "en-US",
    "dir": "ltr",
    "theme_color": "#111111",
    "background_color": "#fafafa",
    "categories": ["food", "lifestyle"],
    "icons": [
        {
            "src": "/i.png",
            "sizes": "192x192",
            "type": "image/png",
            "purpose": "monochrome"
        }
    ],
    "screenshots": [
        {
            "src": "/wide.png",
            "sizes": "1280x720",
            "type": "image/png",
            "form_factor": "wide",
            "label": "Tables"
        }
    ],
    "shortcuts": [
        {
            "name": "New booking",
            "short_name": "Book",
            "description": "Book a table",
            "url": "/book",
            "icons": [
                {
                    "src": "/book.png",
                    "sizes": "96x96",
                    "type": "image/png"
                }
            ]
        }
    ]
}"##
        );
    }
}
