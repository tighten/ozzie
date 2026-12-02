use laravel::db::{self, seeder};
use laravel::model::{FoundOrCreated, create, update};
use laravel::storage;
use serde::Deserialize;

use crate::models::Project;

#[derive(Deserialize)]
struct ListedProject {
    namespace: String,
    name: String,
    packagist_name: Option<String>,
}

/// Seeds the projects listed in `projects.json`, or in `projects.json.dist` when there's no local list.
#[seeder]
pub async fn projects() -> laravel::Result<()> {
    let root = storage::disk("root")?;
    let file = if root.exists("projects.json").await? {
        "projects.json"
    } else {
        "projects.json.dist"
    };

    for listed in root.json::<Vec<ListedProject>>(file).await? {
        let ListedProject {
            namespace,
            name,
            packagist_name,
        } = listed;

        let found = Project::update_or_create(
            Project::namespace.eq(&namespace) & Project::name.eq(&name),
            create!(Project { packagist_name, .. }),
        )
        .found_or_created()
        .await?;

        if let FoundOrCreated::Created(mut project) = found {
            update!(project {
                issues_count: 0,
                pull_requests_count: 0,
                issues: db::Json(Vec::new()),
                pull_requests: db::Json(Vec::new()),
            })
            .await?;
        }
    }

    Ok(())
}
