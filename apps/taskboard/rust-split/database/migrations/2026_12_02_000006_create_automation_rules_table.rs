use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("automation_rules", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("name").length(100);
            table.string("trigger").length(30);
            table.jsonb("conditions").default("[]");
            table.jsonb("actions");
            table.boolean("enabled").default(true);
            table.timestamps();

            table.index(["project_id", "trigger"]);
            table.index(["organization_id"]);
        })
        .await?;

    tx.schema()
        .create("webhooks", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.text("url");
            table.string("secret").length(64);
            table.jsonb("events");
            table.boolean("enabled").default(true);
            table.timestamp("last_delivered_at").nullable();
            table.timestamps();

            table.index(["organization_id"]);
        })
        .await?;

    tx.schema()
        .create("webhook_deliveries", |table| {
            table.id();
            table.foreign_id("webhook_id").constrained().cascade_on_delete();
            table.string("event").length(50);
            table.jsonb("payload");
            table.integer("status_code").nullable();
            table.timestamp("attempted_at");
            table.boolean("succeeded");
            table.timestamps();

            table.index(["webhook_id", "attempted_at"]);
        })
        .await
}
