use laravel::cache;
use laravel::http::client::{self, Error, Response};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{FetchResult, Project, Source};

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Downloads {
    pub total: u32,
    pub monthly: u32,
}

/// The project's download counts, or `None` when Packagist didn't return them.
pub async fn downloads(project: &Project) -> laravel::Result<Option<Downloads>> {
    #[derive(Deserialize)]
    struct Body {
        package: Package,
    }

    #[derive(Deserialize)]
    struct Package {
        downloads: Downloads,
    }

    let Some((vendor, name)) = project.packagist_name.as_deref().and_then(|name| name.split_once('/')) else {
        return Ok(None);
    };

    let response = client::get("https://packagist.org/packages/{vendor}/{name}.json")
        .url_parameters([("vendor", vendor), ("name", name)])
        .retry(2, 500.milliseconds())
        .retry_when(|error, _attempt| matches!(error, Error::Connection(_)))
        .await;

    let response = match response {
        Ok(response) => response,
        Err(Error::Status(response)) => *response,
        Err(error) => {
            laravel::report(error);
            FetchResult::record(project, Source::Packagist, false).await?;

            return Ok(None);
        }
    };

    if response.server_error() {
        tracing::error!(url = %response.url(), "Unable to fetch from Packagist");
    }

    if !response.successful() {
        return Ok(None);
    }

    let downloads = response.json::<Body>()?.package.downloads;
    FetchResult::record(project, Source::Packagist, true).await?;

    Ok(Some(downloads))
}

/// The name of the Packagist package published from this GitHub repository, if there is one.
pub async fn find_package_name(namespace: &str, name: &str) -> laravel::Result<Option<String>> {
    let packages: Vec<SearchResult> = cache::remember(
        &format!("packagist-search::{namespace}-{name}"),
        1.hours(),
        async || search(namespace).await,
    )
    .await?;

    let repository = format!("https://github.com/{namespace}/{name}");

    Ok(packages
        .into_iter()
        .find(|package| package.repository == repository)
        .map(|package| package.name))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SearchResult {
    name: String,
    repository: String,
}

async fn search(vendor: &str) -> laravel::Result<Vec<SearchResult>> {
    #[derive(Deserialize)]
    struct Page {
        results: Vec<SearchResult>,
        next: Option<String>,
    }

    let mut results = Vec::new();
    let mut response: Response = client::get("https://packagist.org/search.json")
        .query([("q", vendor), ("per_page", "100")])
        .await?;

    while response.successful() {
        let page: Page = response.json()?;
        results.extend(page.results);

        let Some(next) = page.next else { break };
        response = client::get(next).await?;
    }

    Ok(results)
}
