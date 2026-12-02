use std::collections::HashSet;

use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;

use crate::config::services::Organization;
use crate::models::{Issue, Project, PullRequest};
use crate::{github, packagist};

/// Fetch the organization's GitHub repositories. By default, repos are only added if they are
/// public, not archived, and not a fork.
#[command("projects:fetch")]
pub async fn fetch_projects(
    /// Include repos marked as archived.
    #[arg(long)]
    archived: bool,
    /// Include repos that are forks of another repo.
    #[arg(long)]
    fork: bool,
    /// Include all public repos (shorthand for --archived --fork).
    #[arg(long)]
    all: bool,
    organization: Section<Organization>,
    console: &mut Console,
) -> laravel::Result<()> {
    console.info(format!("Fetching GitHub repositories for {}...", organization.name));

    let existing: HashSet<String> = Project::all()
        .await?
        .into_iter()
        .map(|project| format!("{}/{}", project.namespace, project.name))
        .collect();

    let repos: Vec<_> = github::repositories(&organization.name)
        .await?
        .into_iter()
        .filter(|repo| all || ((archived || !repo.archived) && (fork || !repo.fork)))
        .collect();

    console.info(format!(
        "Found {} repositories. Adding to projects table...",
        repos.len()
    ));

    let mut added = 0;

    for repo in repos.iter().filter(|repo| !existing.contains(&repo.full_name)) {
        console.line(format!("  Adding {}...", repo.full_name));

        let (namespace, name) = repo.namespace_and_name();
        let packagist_name = packagist::find_package_name(namespace, name).await?;

        create!(Project {
            namespace,
            name,
            packagist_name,
            issues: db::Json(Vec::<Issue>::new()),
            pull_requests: db::Json(Vec::<PullRequest>::new()),
        })
        .await?;

        added += 1;
    }

    console.info(format!("Done! Added {added} projects to the database."));

    super::refresh_cache().await
}
