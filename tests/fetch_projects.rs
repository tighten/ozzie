use app::models::Project;
use laravel::http::client::{self, HttpFake};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn repo(full_name: &str, archived: bool, fork: bool) -> Value {
    json!({ "full_name": full_name, "archived": archived, "fork": fork })
}

/// GitHub lists the organization's repos across two pages, and Packagist knows two of them.
fn fake_github_and_packagist() -> HttpFake {
    client::fake()
        .with(
            "api.github.com/organizations/1/repos?per_page=100&page=2",
            json!([repo("tighten/FlexSlider", false, true), repo("tighten/confomo", true, false)]),
        )
        .with(
            "api.github.com/orgs/tighten/repos*",
            client::response()
                .header(
                    "link",
                    r#"<https://api.github.com/organizations/1/repos?per_page=100&page=2>; rel="next", <https://api.github.com/organizations/1/repos?per_page=100&page=2>; rel="last""#,
                )
                .json(json!([repo("tighten/ziggy", false, false), repo("tighten/collect", false, false)])),
        )
        .with(
            "packagist.org/search.json*",
            json!({
                "results": [
                    { "name": "tighten/ziggy", "repository": "https://github.com/tighten/ziggy" },
                    { "name": "tighten/collect", "repository": "https://github.com/tighten/collect" },
                ],
            }),
        )
        .prevent_stray_requests()
}

#[laravel::test]
async fn it_adds_public_repos_with_their_packagist_names(app: Application) -> laravel::Result<()> {
    let _http = fake_github_and_packagist();

    app.command("projects:fetch")
        .await
        .assert_successful()
        .assert_error_output_contains("Added 2 projects");

    app.assert_database_count("projects", 2).await;
    app.assert_database_has(
        "projects",
        json!({ "namespace": "tighten", "name": "ziggy", "packagist_name": "tighten/ziggy" }),
    )
    .await;
    app.assert_database_has(
        "projects",
        json!({ "namespace": "tighten", "name": "collect", "packagist_name": "tighten/collect" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn the_all_option_includes_archived_repos_and_forks(app: Application) {
    let _http = fake_github_and_packagist();

    app.command("projects:fetch --all").await.assert_successful();

    app.assert_database_count("projects", 4).await;
}

#[laravel::test]
async fn the_archived_option_includes_archived_repos(app: Application) {
    let _http = fake_github_and_packagist();

    app.command("projects:fetch --archived").await.assert_successful();

    app.assert_database_count("projects", 3).await;
    app.assert_database_has("projects", json!({ "name": "confomo", "packagist_name": null }))
        .await;
}

#[laravel::test]
async fn the_fork_option_includes_forks(app: Application) {
    let _http = fake_github_and_packagist();

    app.command("projects:fetch --fork").await.assert_successful();

    app.assert_database_count("projects", 3).await;
    app.assert_database_has("projects", json!({ "name": "FlexSlider" }))
        .await;
}

#[laravel::test]
async fn existing_projects_are_left_alone(app: Application) -> laravel::Result<()> {
    let _http = fake_github_and_packagist();
    let existing = create!(Project::factory() {
        namespace: "tighten",
        name: "ziggy",
        packagist_name: "tightenco/ziggy",
    })
    .await?;

    app.command("projects:fetch").await.assert_successful();

    app.assert_database_count("projects", 2).await;
    let existing_now = Project::find_or_fail(existing.id).await?;
    assert_eq!(existing_now.packagist_name.as_deref(), Some("tightenco/ziggy"));
    assert_eq!(existing_now.updated_at, existing.updated_at);

    Ok(())
}
