use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("task_templates", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(50);
            table.string("title").length(200);
            table.text("description").nullable();
            table.string("priority").length(20).default("none");
            table.integer("estimate_minutes").nullable();
            table.jsonb("label_ids").default("[]");
            table.jsonb("checklist").default("[]");
            table.timestamps();

            table.unique(["project_id", "name"]);
        })
        .await
}
