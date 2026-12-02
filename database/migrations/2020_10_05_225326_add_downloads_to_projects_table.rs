use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "alter table `projects`
            add `downloads_total` int unsigned not null default '0' after `pull_requests`,
            add `downloads_last_30_days` int unsigned not null default '0' after `downloads_total`",
    )
    .statement()
    .await?;

    Ok(())
}
