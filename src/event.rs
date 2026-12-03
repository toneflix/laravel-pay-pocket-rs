use laravel::event::Event;
use laravel::numeric::Decimal;

use crate::models::{Wallet, WalletsLog};

/// Dispatched after a wallet's balance changes. Inside a transaction, its listeners wait for
/// the commit.
#[derive(Debug, Clone, Event)]
pub struct TransactionCompleted {
    /// `inc` for a deposit and `dec` for a payment.
    pub kind: String,
    pub value: Decimal,
    pub wallet: Wallet,
    pub log: WalletsLog,
}
