use laravel::errors::Status;

/// A wallet operation that can't go ahead, mirroring the PHP package's exceptions.
#[derive(Debug, thiserror::Error, Status)]
pub enum Error {
    /// The wallets can't cover the amount (`InsufficientBalanceException` in PHP).
    #[error("{0}")]
    #[status(402)]
    InsufficientBalance(String),

    /// The deposit request is invalid (`InvalidDepositException` in PHP).
    #[error("{0}")]
    #[status(422)]
    InvalidDeposit(String),

    /// The amount is zero or negative (`InvalidValueException` in PHP).
    #[error("{0}")]
    #[status(422)]
    InvalidValue(String),

    /// The wallet type isn't one of the configured wallets (`InvalidWalletTypeException` in PHP).
    #[error("{0}")]
    #[status(422)]
    InvalidWalletType(String),

    /// The owner has no wallet of the requested type (`WalletNotFoundException` in PHP).
    #[error("{0}")]
    #[status(404)]
    WalletNotFound(String),
}
