use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("alter table `snapshots` add `project_id` bigint unsigned not null")
        .statement()
        .await?;

    tx.query(
        "alter table `snapshots` add constraint `snapshots_project_id_foreign`
            foreign key (`project_id`) references `projects` (`id`)",
    )
    .statement()
    .await?;

    Ok(())
}
