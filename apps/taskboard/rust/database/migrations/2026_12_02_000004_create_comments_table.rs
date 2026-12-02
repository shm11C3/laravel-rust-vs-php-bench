use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comments", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.text("body");
            table.timestamp("edited_at").nullable();
            table.timestamps();

            table.index(["task_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("mentions", |table| {
            table.id();
            table.foreign_id("comment_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["comment_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("attachments", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("filename");
            table.string("path").length(500);
            table.string("mime");
            table.big_integer("size");
            table.timestamps();

            table.index(["task_id"]);
        })
        .await?;

    tx.schema()
        .create("time_entries", |table| {
            table.id();
            table.foreign_id("task_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.date("spent_on");
            table.integer("minutes");
            table.string("note").length(500).nullable();
            table.timestamps();

            table.index(["task_id", "spent_on"]);
            table.index(["user_id", "spent_on"]);
        })
        .await
}
