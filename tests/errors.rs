mod common;

use common::{dec, user};
use laravel::testing::prelude::*;
use pay_pocket::{Error, ManagesWallet, Wallet, WalletsLog};

fn error(result: laravel::Result<impl std::fmt::Debug>) -> String {
    let error = result.expect_err("the operation should fail");
    let error = error
        .downcast_ref::<Error>()
        .unwrap_or_else(|| panic!("expected a pay pocket error, got {error:?}"));

    format!("{error:?}")
}

#[laravel::test(app = common::create)]
async fn depositing_zero_or_less_is_an_invalid_value(_app: Application) {
    let user = user().await;

    for amount in ["0", "-1"] {
        let result = user.deposit("wallet_main", &dec(amount), None).await;

        assert!(error(result).starts_with("InvalidValue"));
    }
}

#[laravel::test(app = common::create)]
async fn depositing_into_an_unknown_wallet_is_an_invalid_wallet_type(_app: Application) {
    let user = user().await;

    user.deposit("wallet_main", &dec("100"), None)
        .await
        .unwrap();

    let result = user.deposit("wallet_invalid", &dec("100"), None).await;

    assert!(error(result).starts_with("InvalidWalletType"));
    assert_eq!(user.wallet_balance().await.unwrap(), dec("100"));
}

#[laravel::test(app = common::create)]
async fn paying_more_than_the_balance_is_insufficient_balance(_app: Application) {
    let user = user().await;

    user.deposit("wallet_main", &dec("234.56"), None)
        .await
        .unwrap();

    let result = user.pay(&dec("234.57"), &[], None).await;

    assert!(error(result).starts_with("InsufficientBalance"));
    assert_eq!(user.wallet_balance().await.unwrap(), dec("234.56"));
}

#[laravel::test(app = common::create)]
async fn a_payment_the_allowed_wallets_cant_cover_charges_nothing(_app: Application) {
    let user = user().await;

    user.deposit("wallet_main", &dec("100"), None)
        .await
        .unwrap();
    user.deposit("wallet_escrow", &dec("50"), None)
        .await
        .unwrap();

    let result = user.pay(&dec("120"), &["wallet_main"], None).await;

    assert!(error(result).starts_with("InsufficientBalance"));
    assert_eq!(
        user.wallet_balance_by_type("wallet_main").await.unwrap(),
        dec("100")
    );
    assert_eq!(
        user.wallet_balance_by_type("wallet_escrow").await.unwrap(),
        dec("50")
    );

    let payments = WalletsLog::query()
        .filter(WalletsLog::log_type.eq("dec"))
        .count()
        .await
        .unwrap();

    assert_eq!(payments, 0);
}

#[laravel::test(app = common::create)]
async fn a_missing_wallet_is_wallet_not_found(_app: Application) {
    let user = user().await;

    let result = user.wallet_balance_by_type("wallet_escrow").await;

    assert!(error(result).starts_with("WalletNotFound"));
    assert_eq!(Wallet::query().count().await.unwrap(), 0);
}

#[laravel::test(app = common::create)]
async fn asking_for_an_unknown_wallet_is_an_invalid_wallet_type(_app: Application) {
    let user = user().await;

    let result = user.wallet_balance_by_type("wallet_invalid").await;

    assert!(error(result).starts_with("InvalidWalletType"));
}

#[laravel::test]
fn errors_carry_http_statuses() {
    let status = |error: Error| laravel::Error::from(error).status().as_u16();

    assert_eq!(status(Error::InsufficientBalance(String::new())), 402);
    assert_eq!(status(Error::InvalidValue(String::new())), 422);
    assert_eq!(status(Error::WalletNotFound(String::new())), 404);
}
