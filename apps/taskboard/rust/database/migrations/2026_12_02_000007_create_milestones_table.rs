use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("milestones", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(100);
            table.text("description").nullable();
            table.date("starts_on").nullable();
            table.date("due_on").nullable();
            table.timestamp("closed_at").nullable();
            table.timestamps();

            table.unique(["project_id", "name"]);
        })
        .await
}
