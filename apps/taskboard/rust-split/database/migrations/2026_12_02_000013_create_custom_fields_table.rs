use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("custom_fields", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(50);
            table.string("kind").length(20);
            table.jsonb("options").nullable();
            table.boolean("required").default(false);
            table.integer("position");
            table.timestamps();

            table.unique(["project_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("custom_field_values", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("custom_field_id").constrained().cascade_on_delete();
            table.text("value");
            table.timestamps();

            table.unique(["task_id", "custom_field_id"]);
            table.index(["custom_field_id", "value"]);
        })
        .await
}
