use app::models::{FetchResult, Project, Source};
use app::notifications::{GitHubFetchFailed, OrgSlack};
use laravel::http::client::{self, HttpFake};
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn issue(number: u64, labels: &[&str], is_pull_request: bool) -> Value {
    json!({
        "number": number,
        "title": format!("Issue {number}"),
        "body": "Something in the readme is unclear.",
        "html_url": format!("https://github.com/tighten/package/issues/{number}"),
        "created_at": "2021-01-01T00:00:00Z",
        "labels": labels.iter().map(|name| json!({ "id": 1, "name": name, "color": "ededed" })).collect::<Vec<_>>(),
        "user": { "login": "appleseed", "id": 1, "html_url": "https://github.com/appleseed" },
        "pull_request": is_pull_request.then(|| json!({ "url": "https://api.github.com/pulls/1" })),
    })
}

fn pull_request(number: u64, labels: &[&str], draft: bool) -> Value {
    json!({
        "number": number,
        "node_id": format!("PR_{number}"),
        "title": format!("Pull request {number}"),
        "body": "This PR adds a readme to the project",
        "html_url": format!("https://github.com/tighten/package/pull/{number}"),
        "created_at": "2021-01-01T00:00:00Z",
        "draft": draft,
        "head": { "ref": "add-readme", "sha": "abc123" },
        "labels": labels.iter().map(|name| json!({ "name": name, "color": "ededed" })).collect::<Vec<_>>(),
        "user": { "login": "johncash", "html_url": "https://github.com/johncash" },
    })
}

/// The repo has one open issue and one open pull request worth counting, among others that aren't.
fn fake_github(name: &str) -> HttpFake {
    client::fake()
        .with(
            &format!("api.github.com/repos/tighten/{name}/issues*"),
            json!([
                issue(1, &["in progress"], false),
                issue(2, &["good first issue"], true),
                issue(3, &["help wanted"], false),
            ]),
        )
        .with(
            &format!("api.github.com/repos/tighten/{name}/pulls*"),
            json!([
                pull_request(4, &[], true),
                pull_request(5, &["in progress"], false),
                pull_request(6, &[], false),
            ]),
        )
        .with(
            &format!("api.github.com/repos/tighten/{name}"),
            json!({ "full_name": format!("tighten/{name}"), "archived": false, "fork": false }),
        )
}

#[laravel::test]
async fn it_stores_open_issues_pull_requests_and_downloads(app: Application) -> laravel::Result<()> {
    let _http = fake_github("existing_package")
        .with(
            "packagist.org/packages/tighten/existing_package.json",
            json!({ "package": { "downloads": { "total": 1000, "monthly": 100, "daily": 3 } } }),
        )
        .prevent_stray_requests();

    let project = create!(Project::factory() {
        name: "existing_package",
        packagist_name: "tighten/existing_package",
    })
    .await?;

    app.command("stats:fetch").await.assert_successful();

    let project = Project::find_or_fail(project.id).await?;
    assert_eq!(project.downloads_total, 1000);
    assert_eq!(project.downloads_last_30_days, 100);
    assert_eq!(project.issues_count, Some(1));
    assert_eq!(project.pull_requests_count, Some(1));
    assert_eq!(project.issue_list()[0].number, 3);
    assert_eq!(project.issue_list()[0].labels[0].name, "help wanted");
    assert_eq!(project.pull_request_list()[0].number, 6);
    assert_eq!(project.pull_request_list()[0].head_ref.as_deref(), Some("add-readme"));
    assert!(!project.is_hidden);

    app.assert_database_has(
        "fetch_results",
        json!({ "project_id": project.id, "type": "github", "success": true }),
    )
    .await;
    app.assert_database_has(
        "fetch_results",
        json!({ "project_id": project.id, "type": "packagist", "success": true }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn it_fetches_every_page_of_issues(app: Application) -> laravel::Result<()> {
    let first_page: Vec<Value> = (1..=100).map(|number| issue(number, &[], false)).collect();

    let _http = client::fake()
        .with(
            "api.github.com/repositories/1/issues?per_page=100&page=2",
            json!([issue(101, &[], false)]),
        )
        .with(
            "api.github.com/repos/tighten/busy_package/issues*",
            client::response()
                .header(
                    "link",
                    r#"<https://api.github.com/repositories/1/issues?per_page=100&page=2>; rel="next""#,
                )
                .json(first_page),
        )
        .with("api.github.com/repos/tighten/busy_package/pulls*", json!([]))
        .with(
            "api.github.com/repos/tighten/busy_package",
            json!({ "full_name": "tighten/busy_package", "archived": false, "fork": false }),
        )
        .prevent_stray_requests();

    let project = create!(Project::factory() { name: "busy_package" }).await?;

    app.command("stats:fetch").await.assert_successful();

    let project = Project::find_or_fail(project.id).await?;
    assert_eq!(project.issues_count, Some(101));
    assert_eq!(project.issue_list().len(), 101);

    Ok(())
}

#[laravel::test]
async fn a_failed_packagist_request_keeps_the_previous_downloads(app: Application) -> laravel::Result<()> {
    let _http = fake_github("404_package")
        .with("packagist.org/packages/tighten/404_package.json", 404)
        .prevent_stray_requests();

    let project = create!(Project::factory() {
        name: "404_package",
        packagist_name: "tighten/404_package",
        downloads_total: 100,
        downloads_last_30_days: 10,
    })
    .await?;

    app.command("stats:fetch").await.assert_successful();

    let project = Project::find_or_fail(project.id).await?;
    assert_eq!(project.downloads_total, 100);
    assert_eq!(project.downloads_last_30_days, 10);
    assert_eq!(project.issues_count, Some(1));
    assert_eq!(project.pull_requests_count, Some(1));

    Ok(())
}

#[laravel::test]
async fn a_packagist_connection_failure_is_recorded(app: Application) -> laravel::Result<()> {
    let http = fake_github("flaky_package")
        .with("packagist.org/*", client::failed_connection())
        .prevent_stray_requests();

    let project = create!(Project::factory() {
        name: "flaky_package",
        packagist_name: "tighten/flaky_package",
        downloads_total: 100,
    })
    .await?;

    app.command("stats:fetch").await.assert_successful();

    let attempts = http
        .sent()
        .iter()
        .filter(|request| request.url().contains("packagist.org"))
        .count();
    assert_eq!(attempts, 2);
    assert_eq!(Project::find_or_fail(project.id).await?.downloads_total, 100);
    app.assert_database_has(
        "fetch_results",
        json!({ "project_id": project.id, "type": "packagist", "success": false }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_deleted_repo_is_hidden(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("api.github.com/repos/tighten/deleted_package", 404)
        .prevent_stray_requests();

    let project = create!(Project::factory() { name: "deleted_package" }).await?;

    app.command("stats:fetch")
        .await
        .assert_successful()
        .assert_error_output_contains("Hiding deleted_package: repo not found on GitHub.");

    assert!(Project::find_or_fail(project.id).await?.is_hidden);

    Ok(())
}

#[laravel::test]
async fn an_archived_repo_is_hidden(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "api.github.com/repos/tighten/archived_package",
            json!({ "full_name": "tighten/archived_package", "archived": true, "fork": false }),
        )
        .prevent_stray_requests();

    let project = create!(Project::factory() { name: "archived_package" }).await?;

    app.command("stats:fetch")
        .await
        .assert_successful()
        .assert_error_output_contains("Hiding archived_package: repo is archived on GitHub.");

    assert!(Project::find_or_fail(project.id).await?.is_hidden);

    Ok(())
}

#[laravel::test]
async fn a_rate_limited_repo_is_skipped_but_not_hidden(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "api.github.com/repos/tighten/rate_limited_package",
            client::response()
                .status(403)
                .json(json!({ "message": "API rate limit exceeded" })),
        )
        .prevent_stray_requests();

    let project = create!(Project::factory() { name: "rate_limited_package" }).await?;

    app.command("stats:fetch")
        .await
        .assert_successful()
        .assert_error_output_contains("Skipping rate_limited_package");

    assert!(!Project::find_or_fail(project.id).await?.is_hidden);

    Ok(())
}

#[laravel::test]
async fn hidden_projects_are_skipped(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();

    Project::factory().hidden().create().await?;

    app.command("stats:fetch").await.assert_successful();

    http.assert_nothing_sent();

    Ok(())
}

fn with_ops_channel() -> Application {
    app::testing::configure()
        .with_env("SLACK_OPS_WEBHOOK_URL", "https://hooks.slack.com/services/ops")
        .create()
}

#[laravel::test(app = with_ops_channel)]
async fn a_failed_issues_fetch_is_recorded_and_reported_to_ops(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let _http = client::fake()
        .with("api.github.com/repos/tighten/broken_package/issues*", 502)
        .with("api.github.com/repos/tighten/broken_package/pulls*", json!([]))
        .with(
            "api.github.com/repos/tighten/broken_package",
            json!({ "full_name": "tighten/broken_package", "archived": false, "fork": false }),
        )
        .prevent_stray_requests();

    let project = create!(Project::factory() { name: "broken_package" }).await?;

    app.command("stats:fetch").await.assert_successful();

    notifications.assert_sent_to_where::<GitHubFetchFailed>(&OrgSlack::ops(), |sent| {
        let failure = sent.notification();

        failure.repo == "tighten/broken_package" && failure.endpoint == "issues" && failure.code == 502
    });

    let results = FetchResult::query()
        .filter(FetchResult::project_id.eq(project.id) & FetchResult::source.eq(Source::Github))
        .get()
        .await?;
    assert_eq!(results.len(), 1);
    assert!(!results[0].success);

    Ok(())
}
