use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("name").length(100);
            table.string("slug").unique();
            table.string("plan").length(20).default("free");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("memberships", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role").length(20);
            table.timestamps();

            table.unique(["organization_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await?;

    tx.schema()
        .create("invitations", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.string("email");
            table.string("role").length(20);
            table.string("token").length(40).unique();
            table.foreign_id("invited_by_id").references("users").cascade_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamps();

            table.index(["organization_id", "email"]);
        })
        .await
}
