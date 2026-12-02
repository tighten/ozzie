use app::models::{Maintainer, Project};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

#[laravel::test]
async fn it_dumps_visible_projects_and_their_maintainers(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("root")?;

    let project = create!(Project::factory() { name: "Whistling" }).await?;
    let maintainer = create!(Maintainer::factory() { github_username: "Suzy Sheep" }).await?;
    project.maintainers().attach(&maintainer).await?;

    create!(Project::factory().hidden() { name: "ChopTheTreeDown" }).await?;
    create!(Maintainer::factory() { github_username: "Zoë Zebra" }).await?;

    app.command("projects:json").await.assert_successful();

    let json: Value = serde_json::from_slice(&disk.get("projects.json.dist").await?)?;
    assert_eq!(
        json,
        json!([{
            "name": "Whistling",
            "namespace": "tighten",
            "packagist_name": null,
            "maintainers": ["Suzy Sheep"],
        }])
    );

    Ok(())
}

#[laravel::test]
async fn the_all_option_includes_hidden_projects(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("root")?;

    Project::factory().count(3).create().await?;
    Project::factory().hidden().count(2).create().await?;

    app.command("projects:json --all").await.assert_successful();

    let json: Vec<Value> = serde_json::from_slice(&disk.get("projects.json.dist").await?)?;
    assert_eq!(json.len(), 5);

    Ok(())
}
