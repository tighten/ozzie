use laravel::console::{Console, command};
use laravel::db;
use laravel::http::client;
use laravel::model::update;
use laravel::notification;

use crate::models::{FetchResult, Issue, Project, PullRequest, Source};
use crate::notifications::{GitHubFetchFailed, OrgSlack};
use crate::{github, packagist};

/// Fetch each project's stats from GitHub and store them in the projects table.
#[command("stats:fetch")]
pub async fn fetch_stats(console: &mut Console) -> laravel::Result<()> {
    let projects = Project::query().filter(Project::is_visible()).get().await?;
    let count = projects.len();

    let mut warnings = Vec::new();
    let mut progress = console.progress(
        count as u64,
        format!("Fetching stats for {count} {}", super::plural("project", count)),
    )?;

    for project in projects {
        progress.message(format!("... {}", project.name));

        if let Some(warning) = fetch_project_stats(project).await? {
            warnings.push(warning);
        }

        progress.advance(1);
    }

    progress.finish("Fetched project stats.")?;

    for warning in warnings {
        console.warn(warning);
    }

    super::refresh_cache().await
}

/// Refresh one project's issues, pull requests, and downloads, returning a warning when it was skipped or hidden.
pub async fn fetch_project_stats(mut project: Project) -> laravel::Result<Option<String>> {
    let repo = match github::repository(&project.namespace, &project.name).await {
        Ok(repo) => repo,
        Err(error) => return Ok(Some(format!("Skipping {}: {error}", project.name))),
    };

    let Some(repo) = repo else {
        update!(project { is_hidden: true }).await?;

        return Ok(Some(format!("Hiding {}: repo not found on GitHub.", project.name)));
    };

    if repo.archived {
        update!(project { is_hidden: true }).await?;

        return Ok(Some(format!("Hiding {}: repo is archived on GitHub.", project.name)));
    }

    let issues: Vec<Issue> = match github::issues(&project.namespace, &project.name).await {
        Ok(issues) => {
            FetchResult::record(&project, Source::Github, true).await?;
            issues
        }
        Err(error) => {
            report_fetch_failure(&project, "issues", error).await?;
            Vec::new()
        }
    };

    let pull_requests: Vec<PullRequest> = match github::pull_requests(&project.namespace, &project.name).await {
        Ok(pull_requests) => pull_requests,
        Err(error) => {
            report_fetch_failure(&project, "pull requests", error).await?;
            Vec::new()
        }
    };

    let issues: Vec<Issue> = issues
        .into_iter()
        .filter(|issue| !is_in_progress(&issue.labels))
        .collect();

    let pull_requests: Vec<PullRequest> = pull_requests
        .into_iter()
        .filter(|pull| !pull.draft && !is_in_progress(&pull.labels))
        .collect();

    let downloads = packagist::downloads(&project).await?;

    update!(project {
        issues_count: issues.len() as u32,
        pull_requests_count: pull_requests.len() as u32,
        issues: db::Json(issues),
        pull_requests: db::Json(pull_requests),
    })
    .await?;

    if let Some(downloads) = downloads {
        update!(project {
            downloads_total: downloads.total,
            downloads_last_30_days: downloads.monthly,
        })
        .await?;
    }

    Ok(None)
}

fn is_in_progress(labels: &[crate::models::Label]) -> bool {
    labels.iter().any(|label| label.name == "in progress")
}

async fn report_fetch_failure(project: &Project, endpoint: &str, error: client::Error) -> laravel::Result<()> {
    let repo = format!("{}/{}", project.namespace, project.name);
    let code = match &error {
        client::Error::Status(response) => response.status().as_u16(),
        _ => 0,
    };

    tracing::warn!(%repo, code, error = %error, "GitHub {endpoint} fetch failed");

    FetchResult::record(project, Source::Github, false).await?;

    notification::to(&OrgSlack::ops())
        .send(GitHubFetchFailed {
            repo,
            endpoint: endpoint.to_string(),
            code,
            error: error_kind(&error).to_string(),
        })
        .await
}

fn error_kind(error: &client::Error) -> &'static str {
    match error {
        client::Error::Connection(_) => "connection",
        client::Error::Status(_) => "status",
        client::Error::Decode(_) => "decode",
        _ => "invalid request",
    }
}
