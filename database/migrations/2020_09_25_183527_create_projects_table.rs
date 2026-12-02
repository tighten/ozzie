use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "create table `projects` (
            `id` bigint unsigned not null auto_increment primary key,
            `namespace` varchar(255) not null,
            `name` varchar(255) not null,
            `maintainers` text not null,
            `issues_count` int unsigned null default '0',
            `pull_requests_count` int unsigned null default '0',
            `issues` longtext null,
            `pull_requests` longtext null,
            `created_at` timestamp null,
            `updated_at` timestamp null
        ) default character set utf8mb4 collate 'utf8mb4_unicode_ci'",
    )
    .statement()
    .await?;

    Ok(())
}
