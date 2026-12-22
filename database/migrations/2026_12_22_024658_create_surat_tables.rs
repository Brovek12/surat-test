use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("penomoran", |table| {
            table.string("kunci").unique();
            table.integer("terakhir");
        })
        .await?;

    tx.schema()
        .create("surat", |table| {
            table.id();
            table.string("nomor").unique();
            table.string("perihal");
        })
        .await
}