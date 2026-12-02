use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "alter table `snapshots`
            add `downloads_total` int unsigned not null default '0' after `old_issue_count`,
            add `downloads_last_30_days` int unsigned not null default '0' after `downloads_total`",
    )
    .statement()
    .await?;

    Ok(())
}
