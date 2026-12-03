//! A multi-wallet Laravel Rust package with transaction logging and payments.
//!
//! This is the Rust port of the [`toneflix/laravel-pay-pocket`](https://github.com/toneflix/laravel-pay-pocket)
//! PHP package. Register [`PayPocketServiceProvider`], run `migrate`, then deposit into and pay
//! from any model with an `i64` key:
//!
//! ```ignore
//! use pay_pocket::ManagesWallet;
//!
//! user.deposit("wallet_main", &"123.45".parse()?, Some("You sold pizza.")).await?;
//! user.pay(&"100".parse()?, &[], None).await?;
//!
//! let balance = user.wallet_balance().await?;
//! ```

mod client_ip;
mod config;
mod error;
mod event;
mod manages_wallet;
mod models;
mod owner;
mod pocket;
mod provider;

pub use client_ip::{capture_client_ip, client_ip, with_client_ip};
pub use config::PayPocketConfig;
pub use error::Error;
pub use event::TransactionCompleted;
pub use manages_wallet::ManagesWallet;
pub use models::{Wallet, WalletsLog};
pub use owner::{Owner, WalletOwner};
pub use pocket::PayPocket;
pub use provider::PayPocketServiceProvider;

/// Resolve the [`PayPocket`] service from the application container, the Rust counterpart of
/// the PHP package's `LaravelPayPocket` facade.
///
/// # Errors
///
/// Returns an error when [`PayPocketServiceProvider`] isn't registered.
pub async fn pay_pocket() -> laravel::Result<laravel::container::Inject<PayPocket>> {
    laravel::resolve::<PayPocket>().await
}
