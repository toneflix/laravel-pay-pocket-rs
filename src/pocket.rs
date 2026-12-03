use laravel::db;
use laravel::model::{Model, create, update};
use laravel::numeric::Decimal;

use crate::client_ip::client_ip;
use crate::config::PayPocketConfig;
use crate::error::Error;
use crate::event::TransactionCompleted;
use crate::models::{Wallet, WalletsLog};
use crate::owner::{Owner, WalletOwner};

/// The wallet service, the counterpart of the PHP package's `PocketServices` and its
/// `LaravelPayPocket` facade.
///
/// The service provider registers it as a singleton. Resolve it with [`crate::pay_pocket`], or
/// call the same operations on an owner through [`crate::ManagesWallet`].
/// The decimal places of the balance columns.
const SCALE: i64 = 2;

#[derive(Debug, Clone, Default)]
pub struct PayPocket {
    config: PayPocketConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Increment,
    Decrement,
}

impl Direction {
    fn as_str(self) -> &'static str {
        match self {
            Self::Increment => "inc",
            Self::Decrement => "dec",
        }
    }
}

impl PayPocket {
    pub fn new(config: PayPocketConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &PayPocketConfig {
        &self.config
    }

    /// Deposit `amount` into the owner's wallet of `wallet_type`, creating the wallet on its
    /// first deposit.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidWalletType`] for a type that isn't configured and
    /// [`Error::InvalidValue`] for an amount that isn't positive.
    pub async fn deposit(
        &self,
        owner: &impl WalletOwner,
        wallet_type: &str,
        amount: &Decimal,
        notes: Option<&str>,
    ) -> laravel::Result<bool> {
        if !self.config.has_wallet(wallet_type) {
            return Err(Error::InvalidWalletType("Invalid deposit type.".into()).into());
        }

        if *amount <= Decimal::from(0) {
            return Err(Error::InvalidValue("Invalid value to deposit".into()).into());
        }

        let owner = owner.wallet_owner();

        db::transaction(async |_| {
            let wallet = Wallet::first_or_create(
                Wallet::owner_type.eq(&owner.owner_type)
                    & Wallet::owner_id.eq(owner.owner_id)
                    & Wallet::wallet_type.eq(wallet_type),
                create!(Wallet { .. }),
            )
            .await?;

            self.change_balance(wallet.id, Direction::Increment, amount, notes)
                .await?;

            Ok(true)
        })
        .await
    }

    /// Pay `order_value` from the owner's wallets in priority order, limited to
    /// `allowed_wallets` unless it's empty. Returns a log for each wallet charged.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InsufficientBalance`] when the wallets can't cover the order. Nothing
    /// is charged then.
    pub async fn pay(
        &self,
        owner: &impl WalletOwner,
        order_value: &Decimal,
        allowed_wallets: &[&str],
        notes: Option<&str>,
    ) -> laravel::Result<Vec<WalletsLog>> {
        if !self.has_sufficient_balance(owner, order_value).await? {
            return Err(Error::InsufficientBalance(
                "Insufficient balance to cover the order.".into(),
            )
            .into());
        }

        let owner = owner.wallet_owner();

        db::transaction(async |_| {
            let mut wallets = self.owned_wallets(&owner).lock_for_update().get().await?;
            wallets.sort_by_key(|wallet| self.config.priority(&wallet.wallet_type));

            let mut remaining = order_value.clone();
            let mut logs = Vec::new();

            for wallet in wallets {
                let allowed = allowed_wallets.is_empty()
                    || allowed_wallets.contains(&wallet.wallet_type.as_str());

                if !allowed || !wallet.has_balance() {
                    continue;
                }

                let deduct = if wallet.balance < remaining {
                    wallet.balance.clone()
                } else {
                    remaining.clone()
                };

                logs.push(
                    self.change_balance(wallet.id, Direction::Decrement, &deduct, notes)
                        .await?,
                );
                remaining = &remaining - &deduct;

                if remaining <= Decimal::from(0) {
                    break;
                }
            }

            if remaining > Decimal::from(0) {
                return Err(Error::InsufficientBalance(
                    "Insufficient total wallet balance to cover the order.".into(),
                )
                .into());
            }

            Ok(logs)
        })
        .await
    }

    /// The owner's total balance across the configured wallets.
    pub async fn check_balance(&self, owner: &impl WalletOwner) -> laravel::Result<Decimal> {
        let wallets = self.owned_wallets(&owner.wallet_owner()).get().await?;

        Ok(wallets
            .iter()
            .fold(Decimal::from(0), |total, wallet| &total + &wallet.balance)
            .round(SCALE))
    }

    /// The balance of the owner's wallet of `wallet_type`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidWalletType`] for a type that isn't configured and
    /// [`Error::WalletNotFound`] when the owner has no such wallet yet.
    pub async fn wallet_balance_by_type(
        &self,
        owner: &impl WalletOwner,
        wallet_type: &str,
    ) -> laravel::Result<Decimal> {
        if !self.config.has_wallet(wallet_type) {
            return Err(
                Error::InvalidWalletType(format!("Invalid wallet type '{wallet_type}'.")).into(),
            );
        }

        let wallet = self
            .owned_wallets(&owner.wallet_owner())
            .filter(Wallet::wallet_type.eq(wallet_type))
            .first()
            .await?;

        match wallet {
            Some(wallet) => Ok(wallet.balance.round(SCALE)),
            None => Err(Error::WalletNotFound(format!(
                "Wallet of type '{wallet_type}' not found."
            ))
            .into()),
        }
    }

    /// Whether the owner's total balance covers `value`.
    pub async fn has_sufficient_balance(
        &self,
        owner: &impl WalletOwner,
        value: &Decimal,
    ) -> laravel::Result<bool> {
        Ok(self.check_balance(owner).await? >= *value)
    }

    /// The owner's wallets of the configured types, at most one for each type.
    pub async fn wallets(&self, owner: &impl WalletOwner) -> laravel::Result<Vec<Wallet>> {
        let mut wallets = self.owned_wallets(&owner.wallet_owner()).get().await?;
        wallets.sort_by_key(|wallet| self.config.priority(&wallet.wallet_type));

        Ok(wallets)
    }

    /// The logs of `wallet`, newest first, one page at a time.
    pub async fn logs(
        &self,
        wallet: &Wallet,
        per_page: u64,
    ) -> laravel::Result<laravel::pagination::Paginator<WalletsLog>> {
        WalletsLog::query()
            .filter(
                WalletsLog::loggable_type.eq(Wallet::META.morph)
                    & WalletsLog::loggable_id.eq(wallet.id),
            )
            .order_by(WalletsLog::id.desc())
            .paginate(per_page)
            .await
    }

    fn owned_wallets(&self, owner: &Owner) -> laravel::db::Builder<Wallet> {
        Wallet::query()
            .filter(
                Wallet::owner_type.eq(&owner.owner_type)
                    & Wallet::owner_id.eq(owner.owner_id)
                    & Wallet::wallet_type.is_in(&self.config.wallets),
            )
            .limit(self.config.wallets.len() as u64)
    }

    /// Lock the wallet, log the change and apply it, the counterpart of the PHP package's
    /// `incrementAndCreateLog` and `decrementAndCreateLog`.
    async fn change_balance(
        &self,
        wallet_id: i64,
        direction: Direction,
        value: &Decimal,
        notes: Option<&str>,
    ) -> laravel::Result<WalletsLog> {
        db::transaction(async |_| {
            let mut wallet = Wallet::query()
                .filter(Wallet::id.eq(wallet_id))
                .lock_for_update()
                .first_or_fail()
                .await?;

            let from = wallet.balance.round(SCALE);
            let to = match direction {
                Direction::Increment => &from + value,
                Direction::Decrement => &from - value,
            }
            .round(SCALE);

            let log = create!(WalletsLog {
                loggable_type: Wallet::META.morph,
                loggable_id: wallet.id,
                wallet_name: &wallet.wallet_type,
                value,
                from,
                to,
                log_type: direction.as_str(),
                status: "Done",
                notes,
                ip: client_ip(),
                reference: self.config.reference(),
            })
            .await?;

            update!(wallet { balance: &log.to }).await?;

            TransactionCompleted {
                kind: direction.as_str().into(),
                value: value.clone(),
                wallet,
                log: log.clone(),
            }
            .dispatch()
            .await?;

            Ok(log)
        })
        .await
    }
}
