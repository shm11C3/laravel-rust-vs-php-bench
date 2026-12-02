use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("__models__", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("body");
            table.decimal("total", 12, 2).nullable();
            table.string("external_ref").nullable();
            table.timestamps();
        })
        .await
}
