use laravel::model::Model;

/// The owner of a set of wallets, stored in the wallets' `owner_type` and `owner_id` columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner {
    pub owner_type: String,
    pub owner_id: i64,
}

impl Owner {
    pub fn new(owner_type: impl Into<String>, owner_id: i64) -> Self {
        Self {
            owner_type: owner_type.into(),
            owner_id,
        }
    }
}

/// Something that owns wallets, the counterpart of the PHP package's `WalletOperations`.
///
/// Every model with an `i64` key is a wallet owner, stored under its morph name (`user` for
/// `User`), so most applications never implement this trait themselves.
pub trait WalletOwner {
    fn wallet_owner(&self) -> Owner;
}

impl<M: Model<Key = i64>> WalletOwner for M {
    fn wallet_owner(&self) -> Owner {
        Owner::new(M::META.morph, *M::META.key.get(self))
    }
}

impl WalletOwner for Owner {
    fn wallet_owner(&self) -> Owner {
        self.clone()
    }
}
