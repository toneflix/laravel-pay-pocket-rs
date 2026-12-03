use laravel::numeric::Decimal;

use crate::models::{Wallet, WalletsLog};
use crate::owner::WalletOwner;
use crate::pay_pocket;

/// Wallet operations on an owner, the counterpart of the PHP package's `ManagesWallet` trait.
///
/// It's implemented for every [`WalletOwner`], so importing it is enough:
///
/// ```ignore
/// use pay_pocket::ManagesWallet;
///
/// user.deposit("wallet_main", &"123.45".parse()?, None).await?;
/// let logs = user.pay(&"100".parse()?, &[], Some("Order #12")).await?;
/// ```
///
/// Each call delegates to the [`crate::PayPocket`] service in the container.
pub trait ManagesWallet: WalletOwner {
    /// See [`crate::PayPocket::deposit`].
    fn deposit(
        &self,
        wallet_type: &str,
        amount: &Decimal,
        notes: Option<&str>,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        let owner = self.wallet_owner();

        async move {
            pay_pocket()
                .await?
                .deposit(&owner, wallet_type, amount, notes)
                .await
        }
    }

    /// See [`crate::PayPocket::pay`].
    fn pay(
        &self,
        order_value: &Decimal,
        allowed_wallets: &[&str],
        notes: Option<&str>,
    ) -> impl Future<Output = laravel::Result<Vec<WalletsLog>>> + Send {
        let owner = self.wallet_owner();

        async move {
            pay_pocket()
                .await?
                .pay(&owner, order_value, allowed_wallets, notes)
                .await
        }
    }

    /// The total balance across the configured wallets, `getWalletBalance` in PHP.
    fn wallet_balance(&self) -> impl Future<Output = laravel::Result<Decimal>> + Send {
        let owner = self.wallet_owner();

        async move { pay_pocket().await?.check_balance(&owner).await }
    }

    /// See [`crate::PayPocket::wallet_balance_by_type`].
    fn wallet_balance_by_type(
        &self,
        wallet_type: &str,
    ) -> impl Future<Output = laravel::Result<Decimal>> + Send {
        let owner = self.wallet_owner();

        async move {
            pay_pocket()
                .await?
                .wallet_balance_by_type(&owner, wallet_type)
                .await
        }
    }

    /// See [`crate::PayPocket::has_sufficient_balance`].
    fn has_sufficient_balance(
        &self,
        value: &Decimal,
    ) -> impl Future<Output = laravel::Result<bool>> + Send {
        let owner = self.wallet_owner();

        async move {
            pay_pocket()
                .await?
                .has_sufficient_balance(&owner, value)
                .await
        }
    }

    /// See [`crate::PayPocket::wallets`].
    fn wallets(&self) -> impl Future<Output = laravel::Result<Vec<Wallet>>> + Send {
        let owner = self.wallet_owner();

        async move { pay_pocket().await?.wallets(&owner).await }
    }
}

impl<T: WalletOwner> ManagesWallet for T {}
