use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("alter table `projects` add `packagist_name` varchar(255) null after `name`")
        .statement()
        .await?;

    Ok(())
}
