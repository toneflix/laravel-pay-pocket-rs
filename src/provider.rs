use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::client_ip::capture_client_ip;
use crate::config::PayPocketConfig;
use crate::pocket::PayPocket;

laravel::db::migrations!(fn migrations = "database/migrations");

/// Registers [`PayPocketConfig`], the [`PayPocket`] singleton, the `wallets` and
/// `wallets_logs` migrations and the middleware that records each request's client IP.
pub struct PayPocketServiceProvider;

impl ServiceProvider for PayPocketServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(PayPocketConfig::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let config = app.config().section::<PayPocketConfig>();

            Ok(PayPocket::new(config.clone()))
        });

        app.migrations().add(migrations());

        app.middleware().append(capture_client_ip);
    }
}
