mod fetch_projects;
mod fetch_stats;
mod output_stats;
mod projects_json;
mod send_stats_to_slack;
mod snapshot;

use laravel::schedule::{self, Schedule, Weekday};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("projects:fetch").daily();
    schedule.command("stats:snapshot").daily();
    schedule.command("stats:fetch").hourly();
    schedule.command("stats:slack").weekly_on(Weekday::Friday, "06:00");
}

/// Clear cached pages so visitors see freshly fetched stats.
async fn refresh_cache() -> laravel::Result<()> {
    laravel::cache::flush().await?;

    Ok(())
}

fn plural(word: &str, count: usize) -> String {
    if count == 1 {
        word.to_string()
    } else {
        format!("{word}s")
    }
}
