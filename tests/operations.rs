mod common;

use common::{User, dec, user};
use laravel::model::create;
use laravel::testing::prelude::*;
use pay_pocket::{ManagesWallet, Owner, Wallet, WalletsLog};

#[laravel::test(app = common::create)]
async fn a_user_can_deposit_funds(_app: Application) {
    let user = user().await;

    assert!(
        user.deposit("wallet_escrow", &dec("234.56"), None)
            .await
            .unwrap()
    );

    assert_eq!(
        user.wallet_balance_by_type("wallet_escrow").await.unwrap(),
        dec("234.56")
    );
    assert_eq!(user.wallet_balance().await.unwrap(), dec("234.56"));
}

#[laravel::test(app = common::create)]
async fn a_user_can_deposit_twice(_app: Application) {
    let user = user().await;

    user.deposit("wallet_escrow", &dec("234.56"), None)
        .await
        .unwrap();
    user.deposit("wallet_escrow", &dec("789.12"), None)
        .await
        .unwrap();

    assert_eq!(
        user.wallet_balance_by_type("wallet_escrow").await.unwrap(),
        dec("1023.68")
    );
    assert_eq!(user.wallet_balance().await.unwrap(), dec("1023.68"));
    assert_eq!(user.wallets().await.unwrap().len(), 1);
}

#[laravel::test(app = common::create)]
async fn a_user_can_pay_an_order(_app: Application) {
    let user = user().await;

    user.deposit("wallet_escrow", &dec("234.56"), None)
        .await
        .unwrap();
    user.pay(&dec("100.16"), &[], None).await.unwrap();

    assert_eq!(
        user.wallet_balance_by_type("wallet_escrow").await.unwrap(),
        dec("134.40")
    );
    assert_eq!(user.wallet_balance().await.unwrap(), dec("134.40"));
}

#[laravel::test(app = common::create)]
async fn the_highest_priority_wallet_is_charged_first(_app: Application) {
    let user = user().await;

    user.deposit("wallet_escrow", &dec("100.12"), None)
        .await
        .unwrap();
    user.deposit("wallet_main", &dec("234.11"), None)
        .await
        .unwrap();
    user.pay(&dec("100"), &[], None).await.unwrap();

    assert_eq!(
        user.wallet_balance_by_type("wallet_main").await.unwrap(),
        dec("134.11")
    );
    assert_eq!(
        user.wallet_balance_by_type("wallet_escrow").await.unwrap(),
        dec("100.12")
    );
    assert_eq!(user.wallet_balance().await.unwrap(), dec("234.23"));
}

#[laravel::test(app = common::create)]
async fn a_payment_spills_over_into_the_next_wallet(_app: Application) {
    let user = user().await;

    user.deposit("wallet_main", &dec("234.11"), None)
        .await
        .unwrap();
    user.deposit("wallet_escrow", &dec("100.12"), None)
        .await
        .unwrap();

    let logs = user.pay(&dec("334.11"), &[], None).await.unwrap();

    assert_eq!(logs.len(), 2);
    assert_eq!(
        user.wallet_balance_by_type("wallet_main").await.unwrap(),
        dec("0")
    );
    assert_eq!(
        user.wallet_balance_by_type("wallet_escrow").await.unwrap(),
        dec("0.12")
    );
    assert_eq!(user.wallet_balance().await.unwrap(), dec("0.12"));
}

#[laravel::test(app = common::create)]
async fn notes_are_logged_on_deposits_and_payments(_app: Application) {
    let user = user().await;

    user.deposit("wallet_escrow", &dec("234.56"), Some("You sold pizza."))
        .await
        .unwrap();
    user.pay(&dec("234.56"), &["wallet_escrow"], Some("Order #12"))
        .await
        .unwrap();

    for notes in ["You sold pizza.", "Order #12"] {
        let found = WalletsLog::query()
            .filter(WalletsLog::notes.eq(notes))
            .exists()
            .await
            .unwrap();

        assert!(found, "no log has the notes {notes:?}");
    }
}

#[laravel::test(app = common::create)]
async fn every_log_has_a_reference_and_the_balances_around_it(_app: Application) {
    let user = user().await;

    user.deposit("wallet_main", &dec("50"), None).await.unwrap();
    user.deposit("wallet_main", &dec("25.50"), None)
        .await
        .unwrap();

    let log = WalletsLog::query()
        .order_by(WalletsLog::id.desc())
        .first()
        .await
        .unwrap()
        .unwrap();

    assert_eq!(log.reference.as_deref().map(str::len), Some(12));
    assert_eq!(log.status, "Done");
    assert_eq!(log.log_type, "inc");
    assert_eq!(log.wallet_name, "wallet_main");
    assert_eq!(log.from, dec("50"));
    assert_eq!(log.to, dec("75.50"));
    assert_eq!(log.ip, None);
}

#[laravel::test(app = common::create)]
async fn a_payment_returns_its_logs(_app: Application) {
    let user = user().await;

    user.deposit("wallet_escrow", &dec("234.56"), None)
        .await
        .unwrap();

    let logs = user.pay(&dec("100.16"), &[], None).await.unwrap();
    let total = logs.iter().fold(dec("0"), |total, log| &total + &log.value);

    assert_eq!(total, dec("100.16"));
    assert!(logs.iter().all(|log| log.log_type == "dec"));
}

#[laravel::test(app = common::create)]
async fn only_the_allowed_wallets_are_charged(_app: Application) {
    let user = user().await;

    user.deposit("wallet_main", &dec("100"), None)
        .await
        .unwrap();
    user.deposit("wallet_escrow", &dec("234.56"), None)
        .await
        .unwrap();

    let logs = user
        .pay(&dec("234.56"), &["wallet_escrow"], None)
        .await
        .unwrap();

    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0].wallet_name, "wallet_escrow");
    assert_eq!(
        user.wallet_balance_by_type("wallet_main").await.unwrap(),
        dec("100")
    );
    assert_eq!(
        user.wallet_balance_by_type("wallet_escrow").await.unwrap(),
        dec("0")
    );
}

#[laravel::test(app = common::create)]
async fn wallets_belong_to_their_owner(_app: Application) {
    let taylor = user().await;
    let abigail = create!(User { name: "Abigail" }).await.unwrap();

    taylor
        .deposit("wallet_main", &dec("10"), None)
        .await
        .unwrap();
    abigail
        .deposit("wallet_main", &dec("20"), None)
        .await
        .unwrap();

    assert_eq!(taylor.wallet_balance().await.unwrap(), dec("10"));
    assert_eq!(abigail.wallet_balance().await.unwrap(), dec("20"));

    let wallet = Wallet::query()
        .filter(Wallet::owner_id.eq(taylor.id))
        .first()
        .await
        .unwrap()
        .unwrap();

    assert_eq!(wallet.owner_type, "user");
}

#[laravel::test(app = common::create)]
async fn the_service_works_with_an_owner_that_isnt_a_model(_app: Application) {
    let team = Owner::new("team", 7);
    let pocket = pay_pocket::pay_pocket().await.unwrap();

    pocket
        .deposit(&team, "wallet_main", &dec("40"), None)
        .await
        .unwrap();
    pocket.pay(&team, &dec("15"), &[], None).await.unwrap();

    assert_eq!(pocket.check_balance(&team).await.unwrap(), dec("25"));
    assert_eq!(
        pocket
            .wallet_balance_by_type(&team, "wallet_main")
            .await
            .unwrap(),
        dec("25")
    );

    let wallet = pocket.wallets(&team).await.unwrap().remove(0);
    let logs = pocket.logs(&wallet, 10).await.unwrap();

    assert_eq!(logs.items().len(), 2);
    assert_eq!(logs.items()[0].log_type, "dec");
}
