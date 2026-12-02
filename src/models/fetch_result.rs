use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Project;

#[model]
pub struct FetchResult {
    pub id: i64,
    pub project_id: i64,
    #[column("type")]
    pub source: Source,
    #[default]
    pub success: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub project: BelongsTo<Project>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Github,
    Packagist,
}

impl FetchResult {
    pub async fn record(project: &Project, source: Source, success: bool) -> laravel::Result<FetchResult> {
        create!(FetchResult {
            project_id: project.id,
            source,
            success,
        })
        .await
    }
}

#[factory(FetchResult)]
pub struct FetchResultFactory;

impl FetchResultFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<FetchResult> {
        create!(FetchResult {
            project: Project::factory(),
            source: *fake.pick(&[Source::Github, Source::Packagist]),
            success: fake.boolean(90),
        })
    }

    pub fn succeeded(self) -> Self {
        self.state(|result, _| result.success(true))
    }

    pub fn failed(self) -> Self {
        self.state(|result, _| result.success(false))
    }
}
