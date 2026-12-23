use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("assets", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("owner").length(180);
            table.string("address").length(500);
            table.double("area_sqm").nullable();
            table.string("category").length(120).nullable();
            table.double("latitude");
            table.double("longitude");
            table.string("photo_path").nullable();
            table.text("notes").nullable();
            table.timestamps();
            table.index(["user_id", "updated_at"]);
        })
        .await
}
