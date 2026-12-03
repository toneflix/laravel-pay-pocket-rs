mod common;

use common::{User, dec};
use laravel::model::create;
use laravel::testing::prelude::*;
use pay_pocket::{ManagesWallet, WalletsLog};

fn create() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/deposit", async || -> laravel::Result<String> {
                    let user = create!(User { name: "Taylor" }).await?;

                    user.deposit("wallet_main", &dec("15"), None).await?;

                    Ok(user.wallet_balance().await?.to_string())
                });
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn a_deposit_in_a_request_logs_the_client_ip(app: Application) {
    app.get("/deposit")
        .with_ip([203, 0, 113, 7])
        .await
        .assert_ok();

    let log = WalletsLog::query().first().await.unwrap().unwrap();

    assert_eq!(log.ip, Some([203, 0, 113, 7].into()));
}

#[laravel::test(app = common::create)]
async fn work_can_run_for_a_client_ip_outside_a_request(_app: Application) {
    let user = common::user().await;

    pay_pocket::with_client_ip([10, 0, 0, 1].into(), async {
        user.deposit("wallet_main", &dec("5"), None).await.unwrap();
    })
    .await;

    let log = WalletsLog::query().first().await.unwrap().unwrap();

    assert_eq!(log.ip, Some([10, 0, 0, 1].into()));
    assert_eq!(pay_pocket::client_ip(), None);
}
