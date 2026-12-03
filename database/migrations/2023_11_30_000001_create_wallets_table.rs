use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wallets", |table| {
            table.id();
            table.morphs("owner");
            table.string("type").length(20);
            table.decimal("balance", 16, 2).default(0);
            table.timestamps();

            table.unique(["owner_type", "owner_id", "type"]);
        })
        .await
}
