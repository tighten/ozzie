use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "create table `fetch_results` (
            `id` bigint unsigned not null auto_increment primary key,
            `project_id` bigint unsigned not null,
            `type` varchar(255) not null,
            `success` tinyint(1) not null default '0',
            `created_at` timestamp null,
            `updated_at` timestamp null
        ) default character set utf8mb4 collate 'utf8mb4_unicode_ci'",
    )
    .statement()
    .await?;

    tx.query(
        "alter table `fetch_results` add constraint `fetch_results_project_id_foreign`
            foreign key (`project_id`) references `projects` (`id`)",
    )
    .statement()
    .await?;

    Ok(())
}
