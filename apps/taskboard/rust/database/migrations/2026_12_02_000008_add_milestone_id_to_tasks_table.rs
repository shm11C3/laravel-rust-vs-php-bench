use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            // Deleting a milestone keeps its tasks; they just leave the milestone...
            table.foreign_id("milestone_id").nullable().constrained().null_on_delete();

            table.index(["milestone_id"]);
        })
        .await
}
