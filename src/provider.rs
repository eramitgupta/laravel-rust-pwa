use std::future::{Future, ready};

use laravel::config::{Config as AppConfig, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::config::Config;
use crate::{checks, head, routes};

/// Registers the package: its config section, the `<head>` tags, the routes (`/manifest.json`,
/// `/sw.js` and `/offline.html`), the default icons at `/vendor/pwa/`, the offline view, the
/// `pwa_scripts()` template function and the `erag:update-manifest` command.
///
/// ```
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(erag_pwa::PwaServiceProvider);
/// })
/// # ;
/// ```
///
/// At boot it checks the settings. Without a 192x192 and a 512x512 icon, with a precached URL
/// that isn't a path on this site, or with a `start_url` outside the `scope`, the application
/// doesn't start, and the error names the setting to fix: an
/// [`InvalidConfig`](crate::InvalidConfig). Without a maskable icon it starts and reports a
/// [`NoMaskableIcon`](crate::NoMaskableIcon).
#[derive(Clone, Copy, Debug, Default)]
pub struct PwaServiceProvider;

impl ServiceProvider for PwaServiceProvider {
    fn config(&self, config: &mut AppConfig, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));

        let defaults = head::defaults(app.config().section::<Config>());
        app.head().defaults(defaults);

        app.views().namespace("pwa", laravel::embed!("resources/views"));

        #[cfg(feature = "templates")]
        app.views().minijinja(|environment| {
            environment.add_function("pwa_scripts", || {
                laravel::view::minijinja::Value::from_safe_string(crate::scripts())
            });
        });

        app.routing()
            .assets("pwa", laravel::embed!("resources/icons"))
            .routes(|route| {
                route.get("/manifest.json", routes::manifest);
                route.get("/sw.js", routes::service_worker);
                route.get("/offline.html", routes::offline);
            });
    }

    fn boot(&self, app: &Container) -> impl Future<Output = laravel::Result<()>> + Send {
        let checked = checks::check(app.config().section::<Config>()).map(|warning| {
            if let Some(warning) = warning {
                laravel::report(warning);
            }
        });

        ready(checked.map_err(laravel::Error::from))
    }
}
