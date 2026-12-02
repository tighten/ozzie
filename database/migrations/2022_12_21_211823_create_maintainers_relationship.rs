use laravel::db::AnyTransaction;

// The PHP migration also moved maintainers out of the old `projects.maintainers` JSON column. Every
// database with data in that column has already run it, so only the schema changes remain here.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("alter table `projects` drop `maintainers`")
        .statement()
        .await?;

    tx.query(
        "create table `maintainers` (
            `id` bigint unsigned not null auto_increment primary key,
            `github_username` varchar(255) not null,
            `user_id` varchar(255) null,
            `created_at` timestamp null,
            `updated_at` timestamp null
        ) default character set utf8mb4 collate 'utf8mb4_unicode_ci'",
    )
    .statement()
    .await?;

    tx.query(
        "create table `maintainer_project` (
            `id` bigint unsigned not null auto_increment primary key,
            `maintainer_id` bigint unsigned not null,
            `project_id` bigint unsigned not null,
            `created_at` timestamp null,
            `updated_at` timestamp null
        ) default character set utf8mb4 collate 'utf8mb4_unicode_ci'",
    )
    .statement()
    .await?;

    Ok(())
}
