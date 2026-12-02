use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, join_row, model};
use laravel::time::Timestamp;

use crate::models::Project;

#[model]
pub struct Maintainer {
    pub id: i64,
    pub github_username: String,
    pub user_id: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many]
    pub projects: BelongsToMany<Project, MaintainerProject>,
}

#[join_row]
pub struct MaintainerProject {
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[factory(Maintainer)]
pub struct MaintainerFactory;

impl MaintainerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Maintainer> {
        create!(Maintainer {
            github_username: fake.unique().user_name(),
        })
    }
}
