use laravel::db::{self, Condition};
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use serde::{Deserialize, Serialize};

use crate::models::{FetchResult, Maintainer, MaintainerProject, Snapshot, Source};

/// Issues and pull requests count as old once they've been open for more than this many days.
const OLD_AFTER_DAYS: i64 = 30;

#[model]
pub struct Project {
    pub id: i64,
    pub namespace: String,
    pub name: String,
    pub packagist_name: Option<String>,
    #[default]
    pub is_hidden: bool,
    #[default]
    pub issues_count: Option<u32>,
    #[default]
    pub pull_requests_count: Option<u32>,
    pub issues: Option<db::Json<Vec<Issue>>>,
    pub pull_requests: Option<db::Json<Vec<PullRequest>>>,
    #[default]
    pub downloads_total: u32,
    #[default]
    pub downloads_last_30_days: u32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many]
    pub maintainers: BelongsToMany<Maintainer, MaintainerProject>,
    #[has_many]
    pub snapshots: HasMany<Snapshot>,
    #[has_many]
    pub fetch_results: HasMany<FetchResult>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub body: Option<String>,
    pub html_url: String,
    pub created_at: Timestamp,
    pub labels: Vec<Label>,
    pub user: GitHubUser,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PullRequest {
    pub number: u64,
    pub node_id: String,
    pub title: String,
    pub body: Option<String>,
    pub html_url: String,
    pub created_at: Timestamp,
    pub draft: bool,
    pub head_ref: Option<String>,
    pub labels: Vec<Label>,
    pub user: GitHubUser,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Label {
    pub name: String,
    pub color: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitHubUser {
    pub login: String,
    pub html_url: String,
}

impl Project {
    pub fn is_visible() -> Condition {
        Project::is_hidden.eq(false)
    }

    pub fn url(&self) -> String {
        format!("https://github.com/{}/{}", self.namespace, self.name)
    }

    pub fn issue_list(&self) -> &[Issue] {
        self.issues.as_deref().map_or(&[], Vec::as_slice)
    }

    pub fn pull_request_list(&self) -> &[PullRequest] {
        self.pull_requests.as_deref().map_or(&[], Vec::as_slice)
    }

    pub fn old_issues(&self) -> impl Iterator<Item = &Issue> {
        self.issue_list().iter().filter(|issue| is_old(&issue.created_at))
    }

    pub fn old_pull_requests(&self) -> impl Iterator<Item = &PullRequest> {
        self.pull_request_list().iter().filter(|pull| is_old(&pull.created_at))
    }

    pub fn shift_pull_requests(&self) -> impl Iterator<Item = &PullRequest> {
        self.pull_request_list()
            .iter()
            .filter(|pull| pull.head_ref.as_deref().is_some_and(|head| head.starts_with("shift-")))
    }

    pub fn hacktoberfest_issues(&self) -> impl Iterator<Item = &Issue> {
        self.issue_list()
            .iter()
            .filter(|issue| issue.labels.iter().any(|label| label.name == "hacktoberfest"))
    }

    pub fn debt_score(&self) -> f64 {
        let points = self.old_issues().count() * 5
            + self.issues_count.unwrap_or(0) as usize
            + self.old_pull_requests().count() * 25
            + self.pull_requests_count.unwrap_or(0) as usize * 13;

        points as f64 / 100.0
    }

    pub fn has_downloads(&self) -> bool {
        self.downloads_total + self.downloads_last_30_days > 0
    }

    /// The share of this project's fetches in the last 30 days that succeeded, if there were any.
    pub async fn recent_fetch_success_rate(&self, source: Option<Source>) -> laravel::Result<Option<f64>> {
        let mut condition = FetchResult::project_id.eq(self.id)
            & FetchResult::created_at.ge(laravel::now().minus(30.days()).timestamp());

        if let Some(source) = source {
            condition &= FetchResult::source.eq(source);
        }

        let results = FetchResult::query().filter(condition).get().await?;

        if results.is_empty() {
            return Ok(None);
        }

        let successes = results.iter().filter(|result| result.success).count();

        Ok(Some(successes as f64 / results.len() as f64))
    }
}

fn is_old(created_at: &Timestamp) -> bool {
    created_at.diff_in_days(&laravel::now().timestamp()) > OLD_AFTER_DAYS
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            namespace: "tighten",
            name: fake.unique().slug(),
            issues: db::Json(Vec::<Issue>::new()),
            pull_requests: db::Json(Vec::<PullRequest>::new()),
        })
    }

    pub fn hidden(self) -> Self {
        self.state(|project, _| project.is_hidden(true))
    }
}
