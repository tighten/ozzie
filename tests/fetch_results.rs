use app::models::{FetchResult, Project, Source};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_recent_fetch_success_rate_averages_the_last_30_days(_app: Application) -> laravel::Result<()> {
    let project = Project::factory().create().await?;

    assert_eq!(project.recent_fetch_success_rate(None).await?, None);

    for _ in 0..9 {
        create!(FetchResult::factory().succeeded() { project_id: project.id, source: Source::Github }).await?;
    }

    assert_eq!(project.recent_fetch_success_rate(None).await?, Some(1.0));

    create!(FetchResult::factory().failed() { project_id: project.id, source: Source::Packagist }).await?;

    assert_eq!(project.recent_fetch_success_rate(None).await?, Some(0.9));
    assert_eq!(
        project.recent_fetch_success_rate(Some(Source::Packagist)).await?,
        Some(0.0)
    );

    Ok(())
}
