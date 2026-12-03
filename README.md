# Laravel PWA for Rust

**Make your [Laravel for Rust](https://laravel.com/rust) application an installable Progressive Web App.**

[![CI](https://img.shields.io/github/actions/workflow/status/eramitgupta/laravel-rust-pwa/ci.yml?branch=main&label=CI)](https://github.com/eramitgupta/laravel-rust-pwa/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/laravel-rust-pwa)](https://crates.io/crates/laravel-rust-pwa)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-pwa)](https://docs.rs/laravel-rust-pwa)
[![Rust 1.99+](https://img.shields.io/crates/msrv/laravel-rust-pwa)](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/LICENSE.md)

One service provider and one template function give your application a standards-based web app manifest, a service worker with a clear caching strategy, an offline page, an install button and an update prompt. Browsers can then install it on phones and desktops, and it keeps working without a connection.

[crates.io](https://crates.io/crates/laravel-rust-pwa) · [docs.rs](https://docs.rs/laravel-rust-pwa) · [Changelog](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/CHANGELOG.md)

## Features

- **A complete, modern manifest** at `/manifest.json`, built from typed settings: `id`, `name`, `short_name`, `description`, `start_url`, `scope`, `display`, `display_override`, `orientation`, `lang`, `dir`, `theme_color`, `background_color`, `categories`, `icons`, `screenshots` and `shortcuts`. Optional members that aren't set are left out of the JSON.
- **Icons in one place.** Add any number of icons, each with its sizes, type and purpose (`any`, `maskable` or `monochrome`). The same icons give the manifest, the favicon links, the Apple touch icon and the install button. Default icons fill in until you add your own.
- **Checks at boot.** A missing 192x192 or 512x512 icon stops the application with a clear error; a missing maskable icon is reported.
- **A service worker** at `/sw.js`: versioned caches, precached core assets, network-first pages with an offline fallback, cache-first static assets, old caches deleted on activate, and an update flow that tells the page when a new version is ready.
- **An install experience:** an install button using `beforeinstallprompt`, hidden once the app is installed, and a short "Add to Home Screen" hint in Safari on iPhone and iPad.
- **No dependencies** beyond `laravel-rust` and the standard library.
- **Works with a strict Content Security Policy:** the inline `<style>` and `<script>` carry the request's nonce.

## Requirements

- Rust 1.99 or newer
- A Laravel for Rust application on `laravel-rust` 0.1, with its `minijinja` feature, which is on by default
- HTTPS in production. Browsers only run service workers on secure pages; `localhost` counts as secure during development.

## Installation

**1. Add the crate.** The library is imported as `erag_pwa`.

```sh
cargo add laravel-rust-pwa
```

**2. Register the service provider** in `src/app.rs`. It adds the routes, the `<head>` tags, the boot checks and the `pwa_scripts()` template function.

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
}
```

**3. Print the scripts** right before `</body>` in your layout, such as `resources/views/app.html`. The layout's head must print the head tags, with `{{ head() }}` or, in an Inertia application, `{{ inertia_head }}`:

```html
<head>
    {{ inertia_head }}
</head>
<body>
    {{ inertia }}

    {{ pwa_scripts() }}
</body>
```

Open the application, and the browser offers to install it. Outside a template, `erag_pwa::scripts()` returns the same HTML.

## Configuration

The settings are the `erag_pwa::Config` section. Text settings read the `PWA_*` variables in `.env`; every setting is also a field you can set in `with_config`.

### The manifest

| Variable | Field | Default | Manifest member |
| --- | --- | --- | --- |
| `PWA_ID` | `id` | `/` | `id`, which identifies the installed app. Keep it once the app is published |
| `PWA_NAME` | `name` | `APP_NAME`, else `Laravel` | `name`, shown when the app is installed and launched |
| `PWA_SHORT_NAME` | `short_name` | not set | `short_name`, shown under the app's icon |
| `PWA_DESCRIPTION` | `description` | not set | `description` |
| `PWA_START_URL` | `start_url` | `/` | `start_url`, the page the installed app opens. It must be within the scope |
| `PWA_SCOPE` | `scope` | `/` | `scope`, the pages that belong to the app and that the service worker controls |
| `PWA_DISPLAY` | `display` | `standalone` | `display`: `fullscreen`, `standalone`, `minimal-ui` or `browser` |
| `PWA_DISPLAY_OVERRIDE` | `display_override` | not set | `display_override`, comma-separated, tried in order before `display`: `window-controls-overlay`, `tabbed`, `fullscreen`, `standalone`, `minimal-ui` or `browser` |
| `PWA_ORIENTATION` | `orientation` | not set | `orientation`: `any`, `natural`, `landscape`, `landscape-primary`, `landscape-secondary`, `portrait`, `portrait-primary` or `portrait-secondary` |
| `PWA_LANG` | `lang` | not set | `lang`, the language of the manifest's text, such as `en-US` |
| `PWA_DIR` | `dir` | not set | `dir`: `ltr`, `rtl` or `auto` |
| `PWA_THEME_COLOR` | `theme_color` | `#ce422b` (Rust orange) | `theme_color`, also the page's `theme-color` tag |
| `PWA_BACKGROUND_COLOR` | `background_color` | `#ce422b` (Rust orange) | `background_color`, for the splash screen |
| `PWA_CATEGORIES` | `categories` | not set | `categories`, comma-separated, such as `business, productivity` |
| | `icons` | the default icons | `icons` |
| | `screenshots` | not set | `screenshots` |
| | `shortcuts` | not set | `shortcuts` |

A setting that isn't set, or is empty, is left out of the manifest. Keywords are read in any letter case, and a value that isn't one of them, such as `PWA_DISPLAY=window`, stops the application from starting with an error that lists the valid values.

### The service worker and the page

| Variable | Field | Default | Description |
| --- | --- | --- | --- |
| `PWA_PRECACHE` | `precache` | not set | Paths on this site to cache when the service worker installs, comma-separated, such as `/, /css/app.css` |
| `PWA_CACHE_VERSION` | `cache_version` | `v1` | Part of the cache names. Change it to drop every cached file |
| `PWA_INSTALL_BUTTON` | `install_button` | `true` | Whether the install button and the iOS hint appear |
| `PWA_UPDATE_PROMPT` | `update_prompt` | `true` | Whether the update bar appears when a new version is ready |

The script logs to the browser console when `APP_DEBUG` is `true`.

### Icons, screenshots and shortcuts

Set them in `with_config`, and put their files in `public/`:

```rust
use erag_pwa::{Config, DisplayOverride, FormFactor, IconPurpose, ManifestIcon, Screenshot, Shortcut};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            let pwa = config.section_mut::<Config>();

            pwa.icons = vec![
                // Favicons, and the manifest's icons shown as they are.
                ManifestIcon::new("/images/icon.svg", "any", "image/svg+xml"),
                ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/icon-512.png", "512x512", "image/png"),
                // The Apple touch icon.
                ManifestIcon::new("/images/apple-touch-icon.png", "180x180", "image/png"),
                // Android crops maskable icons to its own shape.
                ManifestIcon::new("/images/icon-maskable-192.png", "192x192", "image/png")
                    .purpose(IconPurpose::Maskable),
                ManifestIcon::new("/images/icon-maskable-512.png", "512x512", "image/png")
                    .purpose(IconPurpose::Maskable),
                // A single color with transparency, which platforms tint.
                ManifestIcon::new("/images/icon-monochrome.svg", "any", "image/svg+xml")
                    .purpose(IconPurpose::Monochrome),
            ];

            pwa.screenshots = vec![
                Screenshot::new("/images/screenshot-wide.png", "1280x720", "image/png")
                    .form_factor(FormFactor::Wide)
                    .label("The dashboard on a desktop"),
                Screenshot::new("/images/screenshot-narrow.png", "720x1280", "image/png")
                    .form_factor(FormFactor::Narrow)
                    .label("The dashboard on a phone"),
            ];

            pwa.shortcuts = vec![
                Shortcut::new("New booking", "/bookings/create")
                    .short_name("Book")
                    .description("Book a table")
                    .icon(ManifestIcon::new("/images/shortcut-book.png", "96x96", "image/png")),
                Shortcut::new("Bookings", "/bookings"),
            ];

            pwa.display_override = vec![DisplayOverride::WindowControlsOverlay];
        })
}
```

**`ManifestIcon::new(src, sizes, type)`** is an icon in the manifest's `icons`, or in a shortcut's:

| Field | Manifest member | Description |
| --- | --- | --- |
| `src` | `src` | The icon's URL, such as `/images/icon-192.png` for `public/images/icon-192.png` |
| `sizes` | `sizes` | Such as `192x192`, several separated by spaces, or `any` for an SVG |
| `mime_type` | `type` | Such as `image/png` or `image/svg+xml` |
| `purpose` | `purpose` | Set with `.purpose(..)`: `IconPurpose::Any`, `Maskable` or `Monochrome`. Left out, it means `any` |

**`Screenshot::new(src, sizes, type)`**, for Chrome's richer install dialog, takes `.form_factor(FormFactor::Wide)` for desktops or `FormFactor::Narrow` for phones, and a `.label(..)` for screen readers. Give at least one of each.

**`Shortcut::new(name, url)`**, a page the app's icon menu opens directly, takes `.short_name(..)`, `.description(..)` and any number of `.icon(..)`, 96x96 or larger. Its URL must be within the scope.

The icons are configured in one place, and the package uses them everywhere:

- **The manifest** lists every icon.
- **Favicon links:** every icon shown as it is, with the purpose `any` or none, becomes a `<link rel="icon">` with its sizes and type. Maskable and monochrome icons don't, because they'd look wrong in a tab.
- **The Apple touch icon** is the 180x180 icon when there's one, otherwise the first icon shown as it is.
- **The install button** shows the first icon shown as it is.

### Default icons

Until you set `icons`, the package uses its own "PWA" logo in Rust orange: `icon-192x192.png`, `icon-512x512.png` and the maskable `icon-maskable-512x512.png`, served at `/vendor/pwa/`. Put files with the same names in `public/vendor/pwa/` to replace them without any code. `erag_pwa::default_icons()` returns them, to extend them in `with_config`.

### Checks at boot

The provider checks the settings when the application boots. These stop the application, with an error that names the setting to fix:

- No icon with the purpose `any` covers 192x192, or 512x512. Browsers need both to install the app. An SVG icon with the sizes `any` covers both.
- A `PWA_PRECACHE` entry isn't a path on this site, such as `https://cdn.example.com/app.js`.
- `start_url` isn't within `scope`.

A missing maskable icon doesn't stop the application, because the app still installs; Android then shows the icon shrunk inside a white circle. The provider reports a `NoMaskableIcon` warning, and the application starts.

## The service worker

`/sw.js` is generated from the settings, and browsers don't cache it, so changes reach users on their next visit.

| Requests | Strategy |
| --- | --- |
| Install | Precaches the offline page, the manifest, the icons on this site and the `PWA_PRECACHE` paths, bypassing the HTTP cache. Every path must load, or the new version doesn't install |
| Pages | Network first, with navigation preload. When the network fails, the stored copy of a precached page, such as `/`, otherwise the offline page. Only precached pages are stored, so private pages never stay on the device |
| Styles, scripts, images, fonts and the manifest | Cache first, then the network, keeping a copy of each successful response. The runtime cache keeps its newest 200 entries. Offline, a file that isn't cached fails as it would without the service worker |
| Other requests, other sites and anything but `GET` | Not handled by the service worker |
| Activate | Deletes this package's caches from earlier versions, then controls the open pages |

The caches are versioned: their names include `PWA_CACHE_VERSION` and a hash of the package version, the manifest and the precached paths. Changing any of them installs a new version. After changing a file that keeps its name, such as an icon or a script without a hash in its name, change `PWA_CACHE_VERSION`.

### Updates

A new version doesn't take over open pages by itself, so a page never runs with files from two versions. Once it's installed and waiting, the page fires a `pwa:update-ready` event on `window`, and the update bar says "A new version is available" with a Reload button. Reload activates the new version and reloads the page. Pages that stay open look for a new version every hour.

For a prompt of your own, set `PWA_UPDATE_PROMPT=false` and listen for the event. Its `detail.update()` activates the new version and reloads the page:

```js
window.addEventListener("pwa:update-ready", (event) => {
    if (confirm("A new version is available. Reload now?")) {
        event.detail.update();
    }
});
```

### The offline page

The service worker shows `/offline.html` when a page can't load. It says "You're offline" under a connecting loader, in which a laptop sends a packet to a server and back, with a Try again button. Around the message, signal rings ping out over a grid and light it up in the app's theme color. The grid fades out behind the text, so it stays easy to read, and the app's name sits below. When the connection comes back, the page turns green, says "Back online" and reloads by itself. The rings draw on a 2D canvas and the loader is inline SVG, so both work in every browser without the network, and they stay still for users who prefer reduced motion. A theme color too light to show on white falls back to Rust orange.

To change it, create `resources/views/vendor/pwa/offline.html`. It's a view like any other, with the app's `name`, `theme_color` and `icon`, the URL of the main icon, which the service worker precaches, and it must work on its own, without the network, so keep its styles, scripts and images inline. Print `{{ csp_nonce() }}` in their `nonce` attribute when the application uses a Content Security Policy.

## The install button

The button appears when the browser fires `beforeinstallprompt`, opens the browser's install dialog, and hides once the app is installed or when it runs as an installed app. Safari on iPhone and iPad has no install prompt, so it shows a short hint instead: tap Share, then Add to Home Screen. Both can be dismissed for the rest of the session. Set `PWA_INSTALL_BUTTON=false` to leave them out.

The button and the update bar use these CSS variables, which you can change in your own styles:

```css
#pwa-install,
#pwa-update {
    --pwa-background: #111827;
    --pwa-color: #ffffff;
    --pwa-accent: #ce422b;
}
```

## Writing manifest.json

`/manifest.json` serves `public/manifest.json` when it exists, instead of the configured manifest. Write that file from the settings with the command:

```sh
laravel erag:update-manifest
```

Or from code: `Config::manifest` returns the configured `Manifest`, with typed fields, and `save` writes it:

```rust
use erag_pwa::{Config, DisplayMode, Shortcut};

async fn rename_the_app() -> laravel::Result<()> {
    let mut manifest = laravel::config().section::<Config>().manifest();
    manifest.name = "Bookings".to_owned();
    manifest.short_name = Some("Book".to_owned());
    manifest.display = DisplayMode::Fullscreen;
    manifest.shortcuts.push(Shortcut::new("Inbox", "/inbox"));

    manifest.save().await
}
```

Delete `public/manifest.json` to go back to the configured manifest.

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/LICENSE.md).
