use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("alter table `projects` add `is_hidden` tinyint(1) not null default '0' after `packagist_name`")
        .statement()
        .await?;

    Ok(())
}
