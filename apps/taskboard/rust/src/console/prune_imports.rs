use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::time::Timestamp;

use crate::jobs::ImportTasks;

/// Delete uploaded CSV imports that no job picked up, such as after a worker crashed.
#[command("imports:prune")]
pub async fn prune_imports(
    /// How old, in hours, an upload must be before it's considered abandoned.
    #[arg(long, default_value_t = 24)]
    hours: i64,
    console: &mut Console,
) -> laravel::Result<()> {
    let disk = storage::disk("local")?;
    let cutoff = laravel::now().minus(hours.hours()).timestamp();
    let paths: Vec<String> = disk.files(ImportTasks::DIRECTORY).try_collect().await?;
    let mut deleted = 0;

    for path in paths {
        let modified = disk
            .last_modified(&path)
            .await?
            .and_then(|at| Timestamp::try_from(at).ok());

        if modified.is_some_and(|modified| modified < cutoff) {
            disk.delete(&path).await?;
            deleted += 1;
        }
    }

    console.success(format!("Pruned {deleted} abandoned imports."));

    Ok(())
}
