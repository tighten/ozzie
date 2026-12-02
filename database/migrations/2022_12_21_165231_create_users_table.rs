use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "create table `users` (
            `id` bigint unsigned not null auto_increment primary key,
            `name` varchar(255) not null,
            `email` varchar(255) not null,
            `github_id` varchar(255) not null,
            `github_username` varchar(255) not null,
            `avatar_url` varchar(255) null,
            `remember_token` varchar(255) null,
            `created_at` timestamp null,
            `updated_at` timestamp null
        ) default character set utf8mb4 collate 'utf8mb4_unicode_ci'",
    )
    .statement()
    .await?;

    tx.query("alter table `users` add unique `users_github_id_unique`(`github_id`)")
        .statement()
        .await?;

    Ok(())
}
