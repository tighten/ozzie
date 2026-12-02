use laravel::console::{Console, command};
use laravel::storage;
use serde::Serialize;

use crate::models::Project;

#[derive(Serialize)]
struct ListedProject<'a> {
    name: &'a str,
    namespace: &'a str,
    packagist_name: Option<&'a str>,
    maintainers: Vec<&'a str>,
}

/// Dump the list of visible projects to projects.json.dist, ordered by name. Hidden projects are
/// skipped unless you pass --all.
#[command("projects:json")]
pub async fn projects_json(
    /// Include hidden projects.
    #[arg(long)]
    all: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut query = Project::query().with(Project::maintainers).order_by(Project::name);

    if !all {
        query = query.filter(Project::is_visible());
    }

    let projects = query.get().await?;

    console.line(format!("Dumping {} projects to projects.json.dist", projects.len()));

    let listed: Vec<ListedProject> = projects
        .iter()
        .map(|project| ListedProject {
            name: &project.name,
            namespace: &project.namespace,
            packagist_name: project.packagist_name.as_deref(),
            maintainers: project
                .maintainers
                .iter()
                .map(|maintainer| maintainer.github_username.as_str())
                .collect(),
        })
        .collect();

    storage::disk("root")?
        .put("projects.json.dist", pretty_json(&listed)?)
        .await?;

    console.success("Done!");

    Ok(())
}

/// Indent with four spaces, matching the file's existing formatting.
fn pretty_json(value: &impl Serialize) -> laravel::Result<Vec<u8>> {
    let mut json = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut json, formatter);

    value.serialize(&mut serializer)?;

    Ok(json)
}
