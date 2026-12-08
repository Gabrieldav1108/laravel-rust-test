use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("likes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.timestamps();

            table.unique(["post_id", "user_id"]);
        })
        .await
}
