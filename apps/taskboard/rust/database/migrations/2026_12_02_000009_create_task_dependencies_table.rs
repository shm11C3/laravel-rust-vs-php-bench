use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("task_dependencies", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("blocked_by_id").references("tasks").cascade_on_delete();
            table.timestamps();

            table.unique(["task_id", "blocked_by_id"]);
            table.index(["blocked_by_id"]);
        })
        .await
}
