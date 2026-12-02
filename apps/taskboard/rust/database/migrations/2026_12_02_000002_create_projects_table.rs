use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.string("key").length(6);
            table.string("name").length(100);
            table.text("description").nullable();
            table.string("visibility").length(20);
            table.foreign_id("lead_id").nullable().references("users").null_on_delete();
            table.integer("next_task_number").default(1);
            table.timestamp("archived_at").nullable();
            table.timestamps();

            table.unique(["organization_id", "key"]);
        })
        .await?;

    tx.schema()
        .create("project_members", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["project_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await?;

    tx.schema()
        .create("columns", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(50);
            table.integer("position");
            table.integer("wip_limit").nullable();
            table.boolean("is_done").default(false);
            table.timestamps();

            table.index(["project_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("labels", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(30);
            table.string("color").length(7);
            table.timestamps();

            table.unique(["project_id", "name"]);
        })
        .await
}
