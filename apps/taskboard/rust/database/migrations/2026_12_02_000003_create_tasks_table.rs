use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            // Deleting a column with tasks is refused by the app; NO ACTION lets project deletes cascade...
            table.foreign_id("column_id").constrained();
            table.integer("number");
            table.string("title").length(200);
            table.text("description").nullable();
            table.string("priority").length(20).default("none");
            table.foreign_id("assignee_id").nullable().references("users").null_on_delete();
            table.foreign_id("reporter_id").references("users");
            table.foreign_id("parent_id").nullable().references("tasks").cascade_on_delete();
            table.date("due_on").nullable();
            table.integer("estimate_minutes").nullable();
            table.integer("position");
            table.timestamp("completed_at").nullable();
            table.string("recurrence").length(20).default("none");
            table.timestamps();

            table.unique(["project_id", "number"]);
            table.index(["column_id", "position"]);
            table.index(["assignee_id", "completed_at"]);
            table.index(["parent_id"]);
        })
        .await?;

    tx.schema()
        .create("task_labels", |table| {
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("label_id").constrained().cascade_on_delete();

            table.unique(["task_id", "label_id"]);
            table.index(["label_id"]);
        })
        .await?;

    tx.schema()
        .create("checklist_items", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.string("body").length(500);
            table.boolean("is_done").default(false);
            table.integer("position");
            table.timestamps();

            table.index(["task_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("watchers", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["task_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await
}
