use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("action").length(50);
            table.string("subject_type").length(50);
            table.big_integer("subject_id");
            table.jsonb("changes");
            table.string("ip_address").length(45).nullable();
            table.timestamp("created_at").nullable();

            table.index(["organization_id", "created_at"]);
            table.index(["user_id"]);
        })
        .await
}
