use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("activities", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.foreign_id("project_id").nullable().references("projects").cascade_on_delete();
            table.foreign_id("task_id").nullable().references("tasks").null_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind").length(50);
            table.jsonb("properties").default("{}");
            table.timestamps();

            table.index(["project_id", "created_at"]);
            table.index(["task_id", "created_at"]);
            table.index(["organization_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("user_notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind").length(50);
            table.foreign_id("task_id").nullable().references("tasks").null_on_delete();
            table.jsonb("data");
            table.timestamp("read_at").nullable();
            table.timestamps();

            table.index(["user_id", "read_at", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("saved_filters", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(50);
            table.jsonb("filters");
            table.timestamps();

            table.unique(["user_id", "project_id", "name"]);
        })
        .await
}
