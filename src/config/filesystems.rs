use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    // The project root, where projects.json and projects.json.dist live.
    filesystems.add_disk("root", LocalDisk::new("."));

    filesystems
}
