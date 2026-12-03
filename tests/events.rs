mod common;

use common::{dec, user};
use laravel::event;
use laravel::testing::prelude::*;
use pay_pocket::{ManagesWallet, TransactionCompleted};

#[laravel::test(app = common::create)]
async fn each_balance_change_dispatches_transaction_completed(_app: Application) {
    let events = event::fake();
    let user = user().await;

    user.deposit("wallet_main", &dec("60"), None).await.unwrap();
    user.deposit("wallet_escrow", &dec("40"), None)
        .await
        .unwrap();
    user.pay(&dec("80"), &[], None).await.unwrap();

    events.assert_dispatched_times::<TransactionCompleted>(4);
    events.assert_dispatched_where::<TransactionCompleted>(|event| {
        event.kind == "dec"
            && event.wallet.wallet_type == "wallet_escrow"
            && event.value == dec("20")
            && event.log.to == dec("20")
    });
}

#[laravel::test(app = common::create)]
async fn a_failed_payment_dispatches_nothing(_app: Application) {
    let user = user().await;

    user.deposit("wallet_main", &dec("10"), None).await.unwrap();

    let events = event::fake();

    assert!(user.pay(&dec("20"), &[], None).await.is_err());
    events.assert_not_dispatched::<TransactionCompleted>();
}
