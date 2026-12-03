# Changelog

All notable changes to `laravel-rust-pwa` will be documented in this file.

## Unreleased

### Added

- `PwaServiceProvider` and a `Config` section read from `PWA_*` variables, for Laravel for Rust (`laravel-rust` 0.1). No dependencies beyond `laravel-rust` and the standard library.
- A complete web app manifest at `/manifest.json`, served as `application/manifest+json`: `id`, `name`, `short_name`, `description`, `start_url`, `scope`, `display`, `display_override`, `orientation`, `lang`, `dir`, `theme_color`, `background_color`, `categories`, `icons`, `screenshots` and `shortcuts`. Optional members that aren't set are left out. It serves `public/manifest.json` instead when that file exists.
- Typed manifest values: `Manifest`, `ManifestIcon`, `Screenshot`, `Shortcut`, and the keywords `DisplayMode`, `DisplayOverride`, `Orientation`, `TextDirection`, `IconPurpose` and `FormFactor`. `Config::manifest` builds the manifest, `Manifest::to_json` encodes it and `Manifest::save` writes `public/manifest.json`. A keyword variable with an unknown value stops the application from starting, with the valid values in the error.
- Any number of icons, each with its sizes, type and purpose (`any`, `maskable` or `monochrome`), set in `with_config`. They give the manifest's icons, the favicon links, the Apple touch icon (the 180x180 icon when there's one) and the install button's image.
- Default icons at 192 and 512 pixels, and a maskable 512-pixel icon, in Rust orange, served as package assets at `/vendor/pwa/` and used only when the application sets no icons. Files with the same names in `public/vendor/pwa/` replace them.
- Rust orange (`#ce422b`) as the default `theme_color` and `background_color`, and as the install button's and update bar's accent.
- Checks at boot: no 192x192 or 512x512 icon with the purpose `any`, a precached URL that isn't a path on this site, or a `start_url` outside the `scope` stops the application with an `InvalidConfig` error. A missing maskable icon is reported as a `NoMaskableIcon` warning.
- A service worker at `/sw.js`: versioned caches, precaching of the offline page, the manifest, the icons and the `PWA_PRECACHE` paths, network-first pages with navigation preload and the offline page as the fallback, cache-first static assets with a bounded runtime cache, which fail offline as they would without the service worker when they aren't cached, and old caches deleted on activate.
- An update flow: a new service worker waits until the page accepts it. The page fires `pwa:update-ready`, whose `detail.update()` activates the new version and reloads, and shows an update bar unless `PWA_UPDATE_PROMPT` is `false`.
- The offline page at `/offline.html`, from the `pwa::offline` view: a connecting loader, in which a laptop sends a packet to a server and back, the message and a Try again button, over a grid that signal rings light up in the theme color and that fades out behind the text. It turns green and reloads by itself once the connection is back. It respects reduced motion, gets the app's `name`, `theme_color` and `icon`, shows that icon in the tab, and applications override it with `resources/views/vendor/pwa/offline.html`.
- The `<head>` tags as head defaults: `theme-color`, `mobile-web-app-capable`, the Apple web app tags, the favicon links, the Apple touch icon and the manifest link.
- `{{ pwa_scripts() }}` and `erag_pwa::scripts()`: the install button, using `beforeinstallprompt` and hidden once the app is installed, an "Add to Home Screen" hint in Safari on iPhone and iPad, the update bar, and the service worker registration for the configured scope, which runs only in a secure context. The inline `<style>` and `<script>` carry the request's CSP nonce.
- `erag:update-manifest`, which writes the configured manifest to `public/manifest.json`.
