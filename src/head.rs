//! The `<head>` tags, registered as head defaults.

use laravel::head::{Head, Icon, Link};

use crate::config::Config;
use crate::manifest::FILE as MANIFEST_FILE;

/// The theme color, the web app tags, the manifest link and the icons: a favicon link for every
/// icon shown as it is, and the Apple touch icon, which is the 180x180 icon when there's one.
pub(crate) fn defaults(config: &Config) -> Head {
    let title = config.short_name.as_deref().unwrap_or(&config.name);
    let mut head = Head::new()
        .theme_color(&config.theme_color)
        .web_app_capable()
        .meta("apple-mobile-web-app-capable", "yes")
        .meta("apple-mobile-web-app-status-bar-style", "default")
        .meta("apple-mobile-web-app-title", title)
        .manifest(format!("/{MANIFEST_FILE}"));

    let icons = config.resolved_icons();
    for icon in icons.iter().filter(|icon| icon.is_any()) {
        let mut link = Link::new("icon", &icon.src);
        if !icon.sizes.trim().is_empty() {
            link = link.attr("sizes", &icon.sizes);
        }
        if !icon.mime_type.trim().is_empty() {
            link = link.attr("type", &icon.mime_type);
        }
        head = head.link(link);
    }

    let apple = icons.iter().find(|icon| icon.has_exact_size("180x180"));
    match (apple, config.primary_icon()) {
        (Some(icon), _) => head.apple_touch_icon(Icon::new(&icon.src).sizes("180x180")),
        (None, Some(src)) => head.apple_touch_icon(Icon::new(src)),
        (None, None) => head,
    }
}
