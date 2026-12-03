# Laravel PWA for Rust

**Make your [Laravel for Rust](https://laravel.com/rust) application an installable Progressive Web App.**

[![CI](https://img.shields.io/github/actions/workflow/status/eramitgupta/laravel-rust-pwa/ci.yml?branch=main&label=CI)](https://github.com/eramitgupta/laravel-rust-pwa/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/laravel-rust-pwa)](https://crates.io/crates/laravel-rust-pwa)
[![docs.rs](https://img.shields.io/docsrs/laravel-rust-pwa)](https://docs.rs/laravel-rust-pwa)
[![Rust 1.99+](https://img.shields.io/crates/msrv/laravel-rust-pwa)](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/Cargo.toml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/LICENSE.md)

One service provider and one template function give your application a web app manifest, a service worker, an offline page, an install button and an update prompt. Browsers can then install it on phones and desktops, and it keeps working without a connection.

**[Documentation](https://erag.in/laravel-rust-pwa/)** · [crates.io](https://crates.io/crates/laravel-rust-pwa) · [docs.rs](https://docs.rs/laravel-rust-pwa) · [Changelog](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/CHANGELOG.md)

## Features

- **A complete manifest** at `/manifest.json`, built from typed settings, with icons, screenshots and shortcuts.
- **Icons in one place.** The same icons give the manifest, the favicon links, the Apple touch icon and the install button. Default icons fill in until you add your own.
- **A service worker** at `/sw.js`: precached core files, network-first pages, cache-first static files, versioned caches and an update prompt.
- **An offline page** that the service worker shows when a page can't load, which you can replace with your own view.
- **An install button** when the browser offers installation, and an "Add to Home Screen" hint in Safari on iPhone and iPad.
- **Checks at boot** for missing icons, a start URL outside the scope and precached URLs on other sites.
- **Works with a strict Content Security Policy,** and needs nothing beyond `laravel-rust` and the standard library.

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

**3. Print the scripts** right before `</body>` in your root view, such as `resources/views/app.html`. The view's head must print the head tags, with `{{ head() }}` or, in an Inertia application, `{{ inertia_head }}`:

```html
<head>
    {{ inertia_head }}
</head>
<body>
    {{ inertia }}

    {{ pwa_scripts() }}
</body>
```

Open the application on `localhost`, and the browser offers to install it.

## Usage

### Your own icons

Set the icons in `with_config`, and put their files in `public/`. Browsers need a 192x192 and a 512x512 icon; a maskable icon lets Android crop the icon to its own shape:

```rust
use erag_pwa::{Config, IconPurpose, ManifestIcon};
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
                ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/icon-512.png", "512x512", "image/png"),
                ManifestIcon::new("/images/icon-maskable-512.png", "512x512", "image/png")
                    .purpose(IconPurpose::Maskable),
            ];
        })
}
```

Screenshots, shortcuts and every other member are covered in [Manifest and icons](https://erag.in/laravel-rust-pwa/manifest-and-icons.html).

### Your own update prompt

When a new version of the service worker is ready, the page fires a `pwa:update-ready` event. Set `PWA_UPDATE_PROMPT=false` to leave out the package's update bar, and call `detail.update()` to activate the new version and reload the page:

```js
window.addEventListener("pwa:update-ready", (event) => {
    if (confirm("A new version is available. Reload now?")) {
        event.detail.update();
    }
});
```

## How it works

1. The provider serves `/manifest.json`, `/sw.js` and `/offline.html`, and adds the manifest link, the theme color and the icon links to the page head.
2. `{{ pwa_scripts() }}` registers the service worker for the configured scope, and adds the install button and the update bar.
3. The service worker precaches the offline page, the manifest and the icons. Pages load from the network first, with the offline page as the fallback; styles, scripts, images and fonts load from the cache first.
4. When `/sw.js` changes, the new version waits until the user clicks Reload in the update bar or closes every tab of the app, then deletes the old caches.

## Configuration

The package works with zero configuration. Change only what you need with environment variables:

```ini
PWA_NAME=Bookings
PWA_SHORT_NAME=Book
PWA_THEME_COLOR="#0f766e"
PWA_PRECACHE=/, /css/app.css
```

Every setting, and the `erag_pwa::Config` fields you can set in `with_config`, is listed in the [configuration guide](https://erag.in/laravel-rust-pwa/configuration.html).

## Commands

| Command | What it does |
| --- | --- |
| `laravel erag:update-manifest` | Writes the configured manifest to `public/manifest.json`, which `/manifest.json` then serves. |

## Documentation

The full documentation is at **[erag.in/laravel-rust-pwa](https://erag.in/laravel-rust-pwa/)**:

| Getting started | Usage | Help |
| --- | --- | --- |
| [Introduction](https://erag.in/laravel-rust-pwa/introduction.html) | [Head tags](https://erag.in/laravel-rust-pwa/head-tags.html) | [Testing](https://erag.in/laravel-rust-pwa/testing.html) |
| [Installation](https://erag.in/laravel-rust-pwa/installation.html) | [The pwa_scripts() line](https://erag.in/laravel-rust-pwa/pwa-scripts.html) | [Troubleshooting](https://erag.in/laravel-rust-pwa/troubleshooting.html) |
| [Configuration](https://erag.in/laravel-rust-pwa/configuration.html) | [Manifest and icons](https://erag.in/laravel-rust-pwa/manifest-and-icons.html) | |
| | [Service worker and caching](https://erag.in/laravel-rust-pwa/service-worker.html) | |
| | [Offline page](https://erag.in/laravel-rust-pwa/offline-page.html) | |
| | [Install button](https://erag.in/laravel-rust-pwa/install-button.html) | |
| | [Updating the manifest](https://erag.in/laravel-rust-pwa/updating-the-manifest.html) | |

## Changelog

Please see [CHANGELOG](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/CHANGELOG.md) for what has changed recently.

## Contributing

Please see [CONTRIBUTING](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/CONTRIBUTING.md).

## Security vulnerabilities

Please review [the security policy](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Er Amiit Gupta](https://github.com/eramitgupta)
- [All Contributors](https://github.com/eramitgupta/laravel-rust-pwa/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](https://github.com/eramitgupta/laravel-rust-pwa/blob/main/LICENSE.md) for more information.
