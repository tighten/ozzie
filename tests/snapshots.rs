use app::models::{Issue, Project, PullRequest, Snapshot};
use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

fn issues(count: u64) -> db::Json<Vec<Issue>> {
    db::Json(
        serde_json::from_value(json!(
            (1..=count)
                .map(|number| json!({
                    "number": number,
                    "title": "Issue",
                    "body": null,
                    "html_url": "https://github.com/tighten/ozzie/issues/1",
                    "created_at": laravel::now().timestamp(),
                    "labels": [],
                    "user": { "login": "octocat", "html_url": "https://github.com/octocat" },
                }))
                .collect::<Vec<_>>()
        ))
        .unwrap(),
    )
}

fn pull_requests(count: u64) -> db::Json<Vec<PullRequest>> {
    db::Json(
        serde_json::from_value(json!(
            (1..=count)
                .map(|number| json!({
                    "number": number,
                    "node_id": "PR_1",
                    "title": "Pull request",
                    "body": null,
                    "html_url": "https://github.com/tighten/ozzie/pull/1",
                    "created_at": laravel::now().timestamp(),
                    "draft": false,
                    "head_ref": "feature",
                    "labels": [],
                    "user": { "login": "octocat", "html_url": "https://github.com/octocat" },
                }))
                .collect::<Vec<_>>()
        ))
        .unwrap(),
    )
}

#[laravel::test]
async fn one_snapshot_is_created_for_each_project(app: Application) -> laravel::Result<()> {
    for _ in 0..3 {
        create!(Project::factory() {
            issues_count: 2,
            pull_requests_count: 3,
            issues: issues(2),
            pull_requests: pull_requests(3),
        })
        .await?;
    }

    app.command("stats:snapshot").await.assert_successful();

    app.assert_database_count("snapshots", 3).await;

    for project in Project::all().await? {
        app.assert_database_has(
            "snapshots",
            json!({
                "project_id": project.id,
                "name": project.name,
                "snapshot_date": laravel::now().date().to_string(),
                "debt_score": project.debt_score().to_string(),
                "pull_request_count": 3,
                "old_pull_request_count": 0,
                "issue_count": 2,
                "old_issue_count": 0,
                "downloads_total": 0,
                "downloads_last_30_days": 0,
            }),
        )
        .await;
    }

    Ok(())
}

#[laravel::test]
async fn projects_already_snapshotted_today_are_skipped(app: Application) -> laravel::Result<()> {
    Project::factory().create().await?;

    app.command("stats:snapshot").await.assert_successful();

    app.command("stats:snapshot")
        .await
        .assert_successful()
        .assert_output_contains(&format!("No projects need snapshots for {}", laravel::now().date()));

    app.assert_database_count("snapshots", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_force_option_overwrites_todays_snapshot(app: Application) -> laravel::Result<()> {
    let mut project = create!(Project::factory() { downloads_total: 50 }).await?;

    app.command("stats:snapshot").await.assert_successful();
    app.assert_database_has("snapshots", json!({ "project_id": project.id, "downloads_total": 50 }))
        .await;

    update!(project { downloads_total: 1000 }).await?;

    app.command("stats:snapshot --force").await.assert_successful();

    app.assert_database_count("snapshots", 1).await;
    app.assert_database_has(
        "snapshots",
        json!({ "project_id": project.id, "downloads_total": 1000 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn nothing_is_snapshotted_without_projects(app: Application) {
    app.command("stats:snapshot")
        .await
        .assert_successful()
        .assert_output_contains("No projects need snapshots");

    app.assert_database_empty("snapshots").await;
}

#[laravel::test]
async fn snapshotting_clears_the_cache(app: Application) -> laravel::Result<()> {
    Project::factory().create().await?;
    laravel::cache::put("projects", "stale", 5.minutes()).await?;

    app.command("stats:snapshot").await.assert_successful();

    assert!(!laravel::cache::has("projects").await?);
    assert_eq!(Snapshot::query().count().await?, 1);

    Ok(())
}
