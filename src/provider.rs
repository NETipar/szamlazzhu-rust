use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::{Szamlazzhu, SzamlazzhuConfig};

/// Registers the package with an application.
///
/// Add it in the application's `with_providers` callback. It reads [`SzamlazzhuConfig`] from the
/// environment and registers the [`Szamlazzhu`] client as a singleton.
#[derive(Debug, Clone, Copy, Default)]
pub struct SzamlazzhuServiceProvider;

impl ServiceProvider for SzamlazzhuServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        // The factory runs on first use, so it sees the application's final configuration.
        app.singleton(async |app| Ok(Szamlazzhu::new(app.config().section::<SzamlazzhuConfig>())));
    }
}
