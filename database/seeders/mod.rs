mod projects;

pub use projects::projects;

use laravel::db::seeder;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    projects().await
}
