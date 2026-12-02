use app::models::Project;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn it_outputs_projects_by_debt_score(app: Application) -> laravel::Result<()> {
    create!(Project::factory() { namespace: "acme", name: "project_c", issues_count: 100 }).await?;
    create!(Project::factory() { namespace: "acme", name: "project_a", issues_count: 600 }).await?;
    create!(Project::factory() { namespace: "acme", name: "project_b", issues_count: 300 }).await?;

    let output = app
        .command("stats:output")
        .await
        .assert_successful()
        .output()
        .to_string();

    let a = output.find("acme/project_a").expect("project_a is listed");
    let b = output.find("acme/project_b").expect("project_b is listed");
    let c = output.find("acme/project_c").expect("project_c is listed");
    assert!(a < b && b < c);
    assert!(output.contains("Debt Score"));

    Ok(())
}
