use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            // Deleted accounts leave the tasks they reported behind, without a reporter...
            table.big_integer("reporter_id").nullable().change();
            table.drop_foreign(["reporter_id"]);
            table.foreign(["reporter_id"]).references("users", ["id"]).null_on_delete();
        })
        .await
}
