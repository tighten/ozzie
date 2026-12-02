use laravel::http::client::{self, PendingRequest};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::config::services::GitHub;
use crate::models::{Issue, PullRequest};

#[derive(Clone, Debug, Deserialize)]
pub struct Repo {
    pub full_name: String,
    pub archived: bool,
    pub fork: bool,
}

impl Repo {
    pub fn namespace_and_name(&self) -> (&str, &str) {
        self.full_name.split_once('/').unwrap_or(("", &self.full_name))
    }
}

/// All of the organization's repositories.
pub async fn repositories(org: &str) -> Result<Vec<Repo>, client::Error> {
    paginate(api().get("/orgs/{org}/repos").url_parameters([("org", org)])).await
}

/// The repository, or `None` when GitHub doesn't know it.
pub async fn repository(namespace: &str, name: &str) -> Result<Option<Repo>, client::Error> {
    let response = api()
        .get("/repos/{namespace}/{name}")
        .url_parameters([("namespace", namespace), ("name", name)])
        .await?;

    if response.status() == 404 {
        return Ok(None);
    }

    Ok(Some(response.ensure_successful()?.json()?))
}

/// Every open issue on the repository, excluding pull requests.
pub async fn issues(namespace: &str, name: &str) -> Result<Vec<Issue>, client::Error> {
    #[derive(Deserialize)]
    struct ApiIssue {
        #[serde(flatten)]
        issue: Issue,
        pull_request: Option<serde_json::Value>,
    }

    let issues: Vec<ApiIssue> = paginate(
        api()
            .get("/repos/{namespace}/{name}/issues")
            .url_parameters([("namespace", namespace), ("name", name)]),
    )
    .await?;

    Ok(issues
        .into_iter()
        .filter(|issue| issue.pull_request.is_none())
        .map(|issue| issue.issue)
        .collect())
}

/// Every open pull request on the repository.
pub async fn pull_requests(namespace: &str, name: &str) -> Result<Vec<PullRequest>, client::Error> {
    #[derive(Deserialize)]
    struct ApiPullRequest {
        #[serde(flatten)]
        pull_request: PullRequest,
        head: Head,
    }

    #[derive(Deserialize)]
    struct Head {
        #[serde(rename = "ref")]
        reference: String,
    }

    let pull_requests: Vec<ApiPullRequest> = paginate(
        api()
            .get("/repos/{namespace}/{name}/pulls")
            .url_parameters([("namespace", namespace), ("name", name)]),
    )
    .await?;

    Ok(pull_requests
        .into_iter()
        .map(|api| PullRequest {
            head_ref: Some(api.head.reference),
            ..api.pull_request
        })
        .collect())
}

fn api() -> PendingRequest {
    authenticate(client::base_url("https://api.github.com"))
}

/// Authenticate as Ozzie's OAuth app, which GitHub rate limits far more generously than anonymous requests.
fn authenticate(request: PendingRequest) -> PendingRequest {
    let config = laravel::config();
    let config = config.section::<GitHub>();
    let request = request.accept("application/vnd.github+json");

    match (&config.client_id, &config.client_secret) {
        (Some(id), Some(secret)) => request.basic_auth(id, secret),
        _ => request,
    }
}

/// Fetch every page of a list endpoint, following GitHub's `Link: <..>; rel="next"` headers.
async fn paginate<T: DeserializeOwned>(request: PendingRequest) -> Result<Vec<T>, client::Error> {
    let mut response = request.query([("per_page", 100)]).ensure_successful().await?;
    let mut items: Vec<T> = response.json()?;

    while let Some(next) = response.header("link").and_then(next_page) {
        response = authenticate(client::get(next)).ensure_successful().await?;
        items.extend(response.json::<Vec<T>>()?);
    }

    Ok(items)
}

fn next_page(link: &str) -> Option<String> {
    link.split(',').find_map(|part| {
        let (url, rel) = part.split_once(';')?;

        rel.contains(r#"rel="next""#)
            .then(|| url.trim().trim_start_matches('<').trim_end_matches('>').to_string())
    })
}
