# Contributing

Thanks for your interest in contributing to **Laravel PWA for Rust**! Contributions of all sizes are welcome: bug reports, documentation fixes, tests and code.

## Local development

1. Fork the repository and clone your fork:

   ```sh
   git clone https://github.com/YOUR_USERNAME/laravel-rust-pwa.git
   cd laravel-rust-pwa
   ```

2. Install the stable Rust toolchain. `rust-toolchain.toml` selects it, with `rustfmt` and `clippy`.

3. Make your change, then run the checks. CI runs the same commands:

   ```sh
   cargo fmt --all -- --check
   cargo clippy --locked --all-targets --all-features -- -D warnings
   cargo clippy --locked --lib --no-default-features -- -D warnings
   cargo test --locked --all-targets --all-features
   cargo test --locked --doc --all-features
   cargo publish --dry-run --locked
   ```

4. Try the change in a browser. Add the crate to a Laravel for Rust application as a path dependency, open it on `localhost`, and check Chrome DevTools: **Application → Manifest** lists no installability errors, **Application → Service workers** shows `/sw.js` activated for the scope `/`, and with **Network → Offline** a reload shows the offline page.

## Pull request guidelines

- Keep changes focused on one issue or improvement.
- Add a regression test for a bug fix, and tests for new behavior.
- Use only `laravel-rust` and the standard library. A change that needs another crate is discussed in an issue first.
- Update the README when you change the public API or a setting. Its code runs as doctests, so show only code a reader pastes, with no hidden `#` lines.
- Add an entry to `CHANGELOG.md` under "Unreleased".
- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/). Public types implement `Debug`, and expected failures return errors instead of panicking.
- Keep `Cargo.lock` committed so CI is reproducible.

## Documentation

The guides live on the website, at [erag.in/laravel-rust-pwa](https://erag.in/laravel-rust-pwa/), in the `laravel-rust-pwa` folder of the [erag.in repository](https://github.com/eramitgupta/erag). This repository has no `docs/` folder.

- A change to a setting, the routes, the command, the service worker or the public API needs a matching update to the guides in the erag.in repository. Open that pull request alongside this one.

## The service worker

`resources/sw.js` is the service worker's template. `src/service_worker.rs` fills in the cache version, the offline page's URL and the precached URLs. The cache version includes the crate version, so release any change to the template as a new version: applications then install the new worker and drop the old caches.

## Releasing

Releases are published to crates.io by `.github/workflows/publish.yml` with [Trusted Publishing](https://crates.io/docs/trusted-publishing), so the repository needs no crates.io token.

1. Bump `version` in `Cargo.toml`, for example to `0.0.2`, and run `cargo check` so `Cargo.lock` picks up the new version.
2. Update `CHANGELOG.md`: rename "Unreleased" to the new version and date, such as `## 0.0.2 - 2026-12-15`, and start a new empty "Unreleased" section above it.
3. Commit and push to `main`:

   ```sh
   git commit -am "Release v0.0.2"
   git push origin main
   ```

4. Push a tag that matches the version, with a `v` in front:

   ```sh
   git tag v0.0.2
   git push origin v0.0.2
   ```

The tag starts the workflow. It checks that the tag matches the version in `Cargo.toml`, runs the same checks as CI, then publishes. A tag that doesn't match the version fails before anything is published.

### One-time setup

Trusted Publishing only works for a crate that already exists on crates.io:

1. Publish the first version by hand with a crates.io API token: `cargo login`, then `cargo publish --locked`.
2. On crates.io, open the crate's **Settings → Trusted Publishing**, choose **Add**, then **GitHub**, and enter the repository owner `eramitgupta`, the repository name `laravel-rust-pwa` and the workflow filename `publish.yml`.

Every later release then follows the steps above.

## Reporting bugs

Include the crate version, your Rust version (`rustc --version --verbose`), the browser and its version, what you expected, what happened, and a minimal example.

## Code of conduct

Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).
