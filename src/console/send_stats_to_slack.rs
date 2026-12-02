use laravel::console::command;
use laravel::notification;

use crate::notifications::{OrgSlack, OzzieStats};

/// Send Ozzie stats to Slack.
#[command("stats:slack")]
pub async fn send_stats_to_slack() -> laravel::Result<()> {
    notification::to(&OrgSlack::stats())
        .send(OzzieStats::load().await?)
        .await
}
