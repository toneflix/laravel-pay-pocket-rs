mod common;

use common::{dec, user};
use laravel::testing::prelude::*;
use pay_pocket::{ManagesWallet, PayPocketConfig, WalletsLog};

#[laravel::test(app = common::create)]
async fn the_default_wallets_are_main_then_escrow(_app: Application) {
    let config = laravel::config().section::<PayPocketConfig>().clone();

    assert_eq!(config.wallets, ["wallet_main", "wallet_escrow"]);
    assert_eq!(config.reference_length, 12);
    assert!(config.reference_prefix.is_empty());
}

#[laravel::test]
async fn the_wallets_and_their_order_come_from_the_environment() {
    let app = common::configure()
        .with_env("PAY_POCKET_WALLETS", "wallet_bonus, wallet_main")
        .create();

    app.scope(async || {
        let user = user().await;

        user.deposit("wallet_main", &dec("10"), None).await.unwrap();
        user.deposit("wallet_bonus", &dec("10"), None)
            .await
            .unwrap();
        user.pay(&dec("15"), &[], None).await.unwrap();

        assert_eq!(
            user.wallet_balance_by_type("wallet_bonus").await.unwrap(),
            dec("0")
        );
        assert_eq!(
            user.wallet_balance_by_type("wallet_main").await.unwrap(),
            dec("5")
        );
        assert!(
            user.deposit("wallet_escrow", &dec("1"), None)
                .await
                .is_err()
        );
    })
    .await;
}

#[laravel::test]
async fn references_use_the_configured_prefix_and_generator() {
    let app = common::configure()
        .with_env("PAY_POCKET_REFERENCE_PREFIX", "PP-")
        .with_config(|config, _| {
            config.section_mut::<PayPocketConfig>().reference_generator = Some(|| "fixed".into());
        })
        .create();

    app.scope(async || {
        user()
            .await
            .deposit("wallet_main", &dec("1"), None)
            .await
            .unwrap();

        let log = WalletsLog::query().first().await.unwrap().unwrap();

        assert_eq!(log.reference.as_deref(), Some("PP-fixed"));
    })
    .await;
}

#[laravel::test]
async fn the_reference_length_comes_from_the_environment() {
    let app = common::configure()
        .with_env("PAY_POCKET_REFERENCE_LENGTH", "20")
        .create();

    app.scope(async || {
        user()
            .await
            .deposit("wallet_main", &dec("1"), None)
            .await
            .unwrap();

        let log = WalletsLog::query().first().await.unwrap().unwrap();

        assert_eq!(log.reference.map(|reference| reference.len()), Some(20));
    })
    .await;
}
