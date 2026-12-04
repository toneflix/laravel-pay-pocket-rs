#![allow(dead_code)]

use laravel::foundation::ApplicationBuilder;
use laravel::model::{create, model};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use pay_pocket::PayPocketServiceProvider;

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

laravel::db::migrations!(fn migrations = "tests/database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", database_url())
        .with_providers(|providers| {
            providers.add(PayPocketServiceProvider);
        })
        .with_migrations(migrations())
        .refresh_database()
}

/// The test database, `TEST_DATABASE_URL` when it's set and an in-memory SQLite database
/// otherwise.
fn database_url() -> String {
    std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| "sqlite::memory:".into())
}

pub fn create() -> Application {
    configure().create()
}

pub async fn user() -> User {
    create!(User { name: "Taylor" }).await.unwrap()
}

pub fn dec(value: &str) -> Decimal {
    value.parse().unwrap()
}
