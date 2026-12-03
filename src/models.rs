use std::net::IpAddr;

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// One wallet of an owner, holding the balance of one wallet type.
#[model]
pub struct Wallet {
    pub id: i64,
    pub owner_type: String,
    pub owner_id: i64,
    #[column("type")]
    pub wallet_type: String,
    #[default]
    pub balance: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Wallet {
    /// Whether the balance is more than zero.
    pub fn has_balance(&self) -> bool {
        self.balance > Decimal::from(0)
    }
}

/// A record of one change to a wallet's balance.
#[model(table = "wallets_logs")]
pub struct WalletsLog {
    pub id: i64,
    pub loggable_type: String,
    pub loggable_id: i64,
    pub wallet_name: String,
    pub value: Decimal,
    pub from: Decimal,
    pub to: Decimal,
    #[column("type")]
    pub log_type: String,
    #[default]
    pub status: String,
    pub notes: Option<String>,
    pub ip: Option<IpAddr>,
    pub reference: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
