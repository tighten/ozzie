use laravel::console::{Console, command};

use crate::models::Project;

/// Output project stats to the console.
#[command("stats:output")]
pub async fn output_stats(console: &mut Console) -> laravel::Result<()> {
    let mut projects = Project::all().await?;
    projects.sort_by(|a, b| b.debt_score().total_cmp(&a.debt_score()));

    console.new_line();
    console.table(
        ["Project", "Debt Score"],
        projects.iter().map(|project| {
            [
                format!("{}/{}", project.namespace, project.name),
                project.debt_score().to_string(),
            ]
        }),
    );
    console.new_line();

    Ok(())
}
