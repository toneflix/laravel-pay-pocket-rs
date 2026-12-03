use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wallets_logs", |table| {
            table.id();
            table.morphs("loggable");
            table.string("wallet_name");
            table.decimal("value", 16, 2);
            table.decimal("from", 16, 2);
            table.decimal("to", 16, 2);
            table.string("type");
            table.string("status").default("Pending");
            table.string("notes").nullable();
            table.ip_address("ip").nullable();
            table.string("reference").nullable();
            table.timestamps();
        })
        .await
}
