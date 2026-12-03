//! The manifest's images and shortcuts.

use super::keywords::{FormFactor, IconPurpose};
use crate::json::Object;

/// An icon in the manifest's `icons`, or in a shortcut's.
///
/// ```
/// use erag_pwa::{IconPurpose, ManifestIcon};
///
/// let icon = ManifestIcon::new("/images/icon-maskable.png", "512x512", "image/png")
///     .purpose(IconPurpose::Maskable);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestIcon {
    /// The icon's URL, such as `/images/icon-192.png` for `public/images/icon-192.png`.
    pub src: String,
    /// The icon's sizes, such as `192x192`, several separated by spaces, or `any` for an SVG.
    pub sizes: String,
    /// The icon's media type, such as `image/png` or `image/svg+xml`: the manifest's `type`.
    pub mime_type: String,
    /// How platforms may use the icon. `None` leaves it out, which means [`IconPurpose::Any`].
    pub purpose: Option<IconPurpose>,
}

impl ManifestIcon {
    /// An icon with its URL, sizes and media type.
    pub fn new(src: impl Into<String>, sizes: impl Into<String>, mime_type: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            sizes: sizes.into(),
            mime_type: mime_type.into(),
            purpose: None,
        }
    }

    /// Set how platforms may use the icon.
    #[must_use]
    pub fn purpose(mut self, purpose: IconPurpose) -> Self {
        self.purpose = Some(purpose);
        self
    }

    /// Whether platforms may show the icon as it is, without cropping or tinting it.
    #[must_use]
    pub fn is_any(&self) -> bool {
        matches!(self.purpose, None | Some(IconPurpose::Any))
    }

    /// Whether the icon is `size`, such as `192x192`, or scales to any size.
    #[must_use]
    pub fn covers(&self, size: &str) -> bool {
        self.sizes
            .split_whitespace()
            .any(|sizes| sizes.eq_ignore_ascii_case(size) || sizes.eq_ignore_ascii_case("any"))
    }

    pub(crate) fn has_exact_size(&self, size: &str) -> bool {
        self.sizes
            .split_whitespace()
            .any(|sizes| sizes.eq_ignore_ascii_case(size))
    }

    pub(crate) fn to_json(&self, depth: usize) -> String {
        Object::new(depth)
            .string("src", &self.src)
            .optional("sizes", Some(&self.sizes))
            .optional("type", Some(&self.mime_type))
            .optional("purpose", self.purpose.map(IconPurpose::as_str))
            .finish()
    }
}

/// A screenshot in the manifest's `screenshots`, which Chrome shows in a richer install dialog.
/// Give at least one `wide` screenshot for desktops and one `narrow` one for phones.
///
/// ```
/// use erag_pwa::{FormFactor, Screenshot};
///
/// let screenshot = Screenshot::new("/images/screenshot-wide.png", "1280x720", "image/png")
///     .form_factor(FormFactor::Wide)
///     .label("The dashboard");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screenshot {
    /// The image's URL.
    pub src: String,
    /// The image's size, such as `1280x720`.
    pub sizes: String,
    /// The image's media type, such as `image/png`: the manifest's `type`.
    pub mime_type: String,
    /// The screens it's for.
    pub form_factor: Option<FormFactor>,
    /// A description of the screenshot, for screen readers.
    pub label: Option<String>,
}

impl Screenshot {
    /// A screenshot with its URL, size and media type.
    pub fn new(src: impl Into<String>, sizes: impl Into<String>, mime_type: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            sizes: sizes.into(),
            mime_type: mime_type.into(),
            form_factor: None,
            label: None,
        }
    }

    /// Set the screens it's for.
    #[must_use]
    pub fn form_factor(mut self, form_factor: FormFactor) -> Self {
        self.form_factor = Some(form_factor);
        self
    }

    /// Set the description of the screenshot.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub(crate) fn to_json(&self, depth: usize) -> String {
        Object::new(depth)
            .string("src", &self.src)
            .optional("sizes", Some(&self.sizes))
            .optional("type", Some(&self.mime_type))
            .optional("form_factor", self.form_factor.map(FormFactor::as_str))
            .optional("label", self.label.as_deref())
            .finish()
    }
}

/// A shortcut in the manifest's `shortcuts`: a page the installed app's icon menu opens
/// directly.
///
/// ```
/// use erag_pwa::{ManifestIcon, Shortcut};
///
/// let shortcut = Shortcut::new("New booking", "/bookings/create")
///     .short_name("Book")
///     .description("Book a table")
///     .icon(ManifestIcon::new("/images/book-96.png", "96x96", "image/png"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcut {
    /// The shortcut's name.
    pub name: String,
    /// A shorter name, for small menus.
    pub short_name: Option<String>,
    /// What the shortcut does.
    pub description: Option<String>,
    /// The page it opens, within the manifest's `scope`.
    pub url: String,
    /// Its icons, 96x96 or larger.
    pub icons: Vec<ManifestIcon>,
}

impl Shortcut {
    /// A shortcut with its name and the page it opens.
    pub fn new(name: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            short_name: None,
            description: None,
            url: url.into(),
            icons: Vec::new(),
        }
    }

    /// Set a shorter name, for small menus.
    #[must_use]
    pub fn short_name(mut self, short_name: impl Into<String>) -> Self {
        self.short_name = Some(short_name.into());
        self
    }

    /// Set what the shortcut does.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Add an icon.
    #[must_use]
    pub fn icon(mut self, icon: ManifestIcon) -> Self {
        self.icons.push(icon);
        self
    }

    pub(crate) fn to_json(&self, depth: usize) -> String {
        Object::new(depth)
            .string("name", &self.name)
            .optional("short_name", self.short_name.as_deref())
            .optional("description", self.description.as_deref())
            .string("url", &self.url)
            .objects("icons", &self.icons, ManifestIcon::to_json)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_know_their_sizes_and_purpose() {
        let icon = ManifestIcon::new("/a.png", "180x180 192X192", "image/png");
        assert!(icon.covers("192x192"));
        assert!(icon.has_exact_size("180x180"));
        assert!(!icon.covers("512x512"));
        assert!(icon.is_any());

        let svg = ManifestIcon::new("/a.svg", "any", "image/svg+xml").purpose(IconPurpose::Any);
        assert!(svg.covers("512x512"));
        assert!(!svg.has_exact_size("180x180"));
        assert!(svg.is_any());

        assert!(
            !ManifestIcon::new("/m.png", "512x512", "image/png")
                .purpose(IconPurpose::Maskable)
                .is_any()
        );
    }

    #[test]
    fn leaves_out_what_is_not_set() {
        assert_eq!(
            ManifestIcon::new("/a.png", "", "").to_json(0),
            "{\n    \"src\": \"/a.png\"\n}"
        );
        assert_eq!(
            Screenshot::new("/s.png", "1280x720", "image/png").to_json(0),
            "{\n    \"src\": \"/s.png\",\n    \"sizes\": \"1280x720\",\n    \"type\": \"image/png\"\n}"
        );
        assert_eq!(
            Shortcut::new("Inbox", "/inbox").to_json(0),
            "{\n    \"name\": \"Inbox\",\n    \"url\": \"/inbox\"\n}"
        );
    }
}
