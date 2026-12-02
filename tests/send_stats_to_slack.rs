use app::models::Project;
use app::notifications::{OrgSlack, OzzieStats};
use laravel::model::create;
use laravel::notification::{self, Slack};
use laravel::testing::prelude::*;

fn with_stats_channel() -> Application {
    app::testing::configure()
        .with_env("SLACK_WEBHOOK_URL", "https://hooks.slack.com/services/stats")
        .with_env("APP_URL", "https://ozzie.test")
        .create()
}

#[laravel::test(app = with_stats_channel)]
async fn it_sends_the_most_indebted_projects_to_slack(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();

    create!(Project::factory() { namespace: "acme", name: "project-a", issues_count: 500 }).await?;
    create!(Project::factory() { namespace: "acme", name: "project-b", issues_count: 700 }).await?;
    create!(Project::factory() { namespace: "acme", name: "debt-free" }).await?;
    create!(Project::factory().hidden() { namespace: "acme", name: "hidden", issues_count: 900 }).await?;

    app.command("stats:slack").await.assert_successful();

    notifications.assert_sent_to_where::<OzzieStats>(&OrgSlack::stats(), |sent| {
        let message = serde_json::to_value(sent.message::<Slack>().unwrap()).unwrap();
        let blocks = message["blocks"].as_array().unwrap();
        let text = |index: usize| blocks[index]["text"]["text"].as_str().unwrap_or_default().to_string();
        let context = |index: usize| {
            blocks[index]["elements"][0]["text"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        };

        message["text"] == "Here are your Ozzie stats! https://ozzie.test"
            && blocks.len() == 5
            && blocks[0]["accessory"]["url"] == "https://ozzie.test"
            && text(1).contains("*<https://github.com/acme/project-b|Acme / Project-b>*: *7*")
            && context(2).contains("PRs: 0 (*0 old*)  Issues: 700 (*0 old*)")
            && text(3).contains("*<https://github.com/acme/project-a|Acme / Project-a>*: *5*")
            && context(4).contains("PRs: 0 (*0 old*)  Issues: 500 (*0 old*)")
    });

    Ok(())
}
