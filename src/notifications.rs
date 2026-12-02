use laravel::notification;
use laravel::notification::ReceivesSlack;
use laravel::slack::{self, Button, Message, Route, Section};

use crate::config::services::Slack;
use crate::models::Project;

/// The organization's Slack channel, reached through an incoming webhook.
pub struct OrgSlack {
    webhook_url: Option<String>,
}

impl OrgSlack {
    /// The channel the weekly stats are posted to.
    pub fn stats() -> Self {
        Self {
            webhook_url: laravel::config().section::<Slack>().webhook_url.clone(),
        }
    }

    /// The channel for operational alerts, falling back to the stats channel.
    pub fn ops() -> Self {
        let config = laravel::config();
        let slack = config.section::<Slack>();

        Self {
            webhook_url: slack.ops_webhook_url.clone().or_else(|| slack.webhook_url.clone()),
        }
    }
}

impl ReceivesSlack for OrgSlack {
    fn slack_route(&self) -> Option<Route> {
        self.webhook_url.as_deref().map(Route::webhook)
    }
}

/// The most indebted projects, posted to Slack each week.
pub struct OzzieStats {
    pub projects: Vec<Project>,
}

/// Slack allows 50 blocks per message: a header, then a section and a context for each project.
const STATS_PROJECT_LIMIT: usize = 24;

impl OzzieStats {
    pub async fn load() -> laravel::Result<Self> {
        let mut projects: Vec<Project> = Project::query()
            .filter(Project::is_visible())
            .get()
            .await?
            .into_iter()
            .filter(|project| project.debt_score() > 0.0)
            .collect();

        projects.sort_by(|a, b| b.debt_score().total_cmp(&a.debt_score()));
        projects.truncate(STATS_PROJECT_LIMIT);

        Ok(Self { projects })
    }
}

#[notification]
impl OzzieStats {
    fn slack(&self, _slack: &OrgSlack) -> Message {
        let url = &laravel::config().app.url;

        let mut message = Message::new(format!("Here are your Ozzie stats! {url}"))
            .username("Ozzie")
            .icon_emoji(":robot_face:")
            .section(Section::new("Here are your Ozzie stats!").accessory(Button::link("Open Ozzie", url)));

        for project in &self.projects {
            let score = project.debt_score();
            let emoji = if score < 1.0 { ":white_check_mark:" } else { ":warning:" };
            let label = format!("{} / {}", title_case(&project.namespace), title_case(&project.name));

            message = message
                .section(Section::new(slack::markdown!(
                    "{} *{}*: *{}*",
                    emoji,
                    slack::link(&project.url(), label),
                    score,
                )))
                .context([slack::markdown!(
                    "PRs: {} (*{} old*)  Issues: {} (*{} old*)",
                    project.pull_requests_count.unwrap_or(0),
                    project.old_pull_requests().count(),
                    project.issues_count.unwrap_or(0),
                    project.old_issues().count(),
                )]);
        }

        message
    }
}

/// Alerts the ops channel that a GitHub API request failed.
pub struct GitHubFetchFailed {
    pub repo: String,
    pub endpoint: String,
    pub code: u16,
    pub error: String,
}

#[notification]
impl GitHubFetchFailed {
    fn slack(&self, _slack: &OrgSlack) -> Message {
        Message::new(format!(
            "GitHub API error fetching {} for {} (HTTP {})",
            self.endpoint, self.repo, self.code
        ))
        .username("Ozzie")
        .icon_emoji(":warning:")
        .section(Section::new(format!(
            ":warning: *GitHub API error*\n*Repo:* {}\n*Endpoint:* {}\n*HTTP Code:* {}\n*Error:* {}",
            self.repo, self.endpoint, self.code, self.error,
        )))
    }
}

/// Uppercase the first letter of each word, like PHP's `ucwords`.
fn title_case(value: &str) -> String {
    let mut capitalize = true;

    value
        .chars()
        .map(|character| {
            let mapped = if capitalize {
                character.to_ascii_uppercase()
            } else {
                character
            };
            capitalize = character.is_whitespace();
            mapped
        })
        .collect()
}
