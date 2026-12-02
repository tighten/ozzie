use laravel::db::AnyTransaction;

// Ozzie's tables are created with the SQL its PHP migrations generated, under the same names, so the
// production database (which already ran them) skips them and fresh databases match it exactly.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "create table `snapshots` (
            `id` int unsigned not null auto_increment primary key,
            `name` varchar(255) not null,
            `snapshot_date` date not null,
            `debt_score` varchar(255) not null default '0',
            `pull_request_count` int not null default '0',
            `old_pull_request_count` int not null default '0',
            `issue_count` int not null default '0',
            `old_issue_count` int not null default '0',
            `created_at` timestamp null,
            `updated_at` timestamp null
        ) default character set utf8mb4 collate 'utf8mb4_unicode_ci'",
    )
    .statement()
    .await?;

    Ok(())
}
