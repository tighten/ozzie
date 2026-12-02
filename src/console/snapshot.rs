use std::collections::HashSet;

use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{Project, Snapshot};

/// Create a snapshot of the current status of all projects' scores.
#[command("stats:snapshot")]
pub async fn snapshot(
    /// Force an update of any snapshots captured today.
    #[arg(short, long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let today = laravel::now().date();
    let projects = projects_to_snapshot(force).await?;

    if projects.is_empty() {
        console.line(format!("No projects need snapshots for {today}"));

        return Ok(());
    }

    let count = projects.len();
    console.line(format!(
        "Getting snapshot for {count} {}",
        super::plural("project", count)
    ));

    console
        .progress_each("Taking snapshots", projects, async |project, mut progress| {
            progress.message(format!("... {}", project.name));

            Snapshot::update_or_create(
                Snapshot::project_id.eq(project.id) & Snapshot::snapshot_date.eq(today),
                create!(Snapshot {
                    name: &project.name,
                    debt_score: project.debt_score().to_string(),
                    issue_count: project.issue_list().len() as i32,
                    old_issue_count: project.old_issues().count() as i32,
                    pull_request_count: project.pull_request_list().len() as i32,
                    old_pull_request_count: project.old_pull_requests().count() as i32,
                    downloads_total: project.downloads_total,
                    downloads_last_30_days: project.downloads_last_30_days,
                    ..
                }),
            )
            .await
        })
        .await?;

    super::refresh_cache().await
}

async fn projects_to_snapshot(force: bool) -> laravel::Result<Vec<Project>> {
    let projects = Project::all().await?;

    if force {
        return Ok(projects);
    }

    let taken_today = Snapshot::query()
        .filter(Snapshot::snapshot_date.eq(laravel::now().date()))
        .get()
        .await?;

    let ids: HashSet<i64> = taken_today.iter().map(|snapshot| snapshot.project_id).collect();
    let names: HashSet<&str> = taken_today.iter().map(|snapshot| snapshot.name.as_str()).collect();

    Ok(projects
        .into_iter()
        .filter(|project| !ids.contains(&project.id) && !names.contains(project.name.as_str()))
        .collect())
}
