use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("analyses", |table| {
            table.id();
            table.long_text("original_cv");
            table.long_text("vacancy");
            table.json("report");
            table.long_text("optimized_cv").nullable();
            table.timestamps();
        })
        .await
}
