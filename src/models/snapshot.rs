use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::Project;

#[model]
pub struct Snapshot {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub snapshot_date: Date,
    #[default]
    pub debt_score: String,
    #[default]
    pub pull_request_count: i32,
    #[default]
    pub old_pull_request_count: i32,
    #[default]
    pub issue_count: i32,
    #[default]
    pub old_issue_count: i32,
    #[default]
    pub downloads_total: u32,
    #[default]
    pub downloads_last_30_days: u32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub project: BelongsTo<Project>,
}

#[factory(Snapshot)]
pub struct SnapshotFactory;

impl SnapshotFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Snapshot> {
        create!(Snapshot {
            project: Project::factory(),
            name: fake.slug(),
            snapshot_date: laravel::now().date(),
        })
    }
}
