use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::storage;

use crate::jobs::ImportTasks;
use crate::models::{Project, User};
use crate::support::import;

/// Import tasks into a project from a CSV file on this machine, as if someone had uploaded it.
/// The import runs right away, checks the file like an upload, and mails the result as usual.
#[command("tasks:import")]
pub async fn import_tasks(
    /// The project's key, such as `WEB`, or its ID.
    project: String,
    /// The CSV file to import.
    file: PathBuf,
    /// The email address of the person the tasks are reported by and the result is mailed to.
    #[arg(long = "as", value_name = "EMAIL")]
    requester: String,
    /// Only check the file and list its problems, without creating anything.
    #[arg(long)]
    check: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(project) = find_project(&project).await? else {
        console.error(format!("There's no project `{project}`."));

        return Ok(1);
    };

    let Some(requester) = User::first_where(User::email.eq(requester.to_lowercase())).await? else {
        console.error(format!("There's no user with the email `{requester}`."));

        return Ok(1);
    };

    if project.viewer_role(&requester).await?.is_none() {
        console.error(format!("{} can't see {}.", requester.email, project.name));

        return Ok(1);
    }

    let contents = tokio::fs::read(&file).await?;

    if check {
        return check_file(&project, &contents, console).await;
    }

    let path = format!("{}/{}.csv", ImportTasks::DIRECTORY, laravel::str::random(40));

    storage::disk("local")?.put(&path, contents).await?;

    ImportTasks {
        project: project.clone(),
        requester: requester.clone(),
        path,
    }
    .dispatch_sync()
    .await?;

    console.success(format!(
        "Imported {} into {}. {} has the results by email.",
        file.display(),
        project.key,
        requester.email
    ));

    Ok(0)
}

/// A project by key, in any letter case, or by ID. Keys repeat across organizations, so a key
/// that more than one project uses finds nothing.
async fn find_project(reference: &str) -> laravel::Result<Option<Project>> {
    if let Ok(id) = reference.parse::<i64>() {
        return Project::find(id).await;
    }

    let mut projects = Project::query()
        .filter(Project::key.eq(reference.to_uppercase()))
        .limit(2)
        .get()
        .await?;

    Ok(if projects.len() == 1 { projects.pop() } else { None })
}

/// Reads the file as the import would and lists what's wrong with it, by line.
async fn check_file(project: &Project, contents: &[u8], console: &mut Console) -> laravel::Result<u8> {
    let assignees = project.assignee_ids_by_email().await?;

    let parsed = import::parse(&import::decode(contents), &assignees);

    if parsed.errors.is_empty() {
        console.success(format!("All {} rows can be imported.", parsed.rows.len()));

        return Ok(0);
    }

    console.table(
        ["Line", "Problem"],
        parsed
            .errors
            .iter()
            .map(|error| [error.line.to_string(), error.message.clone()]),
    );
    console.error(format!(
        "{} rows can be imported, and {} problems need fixing first.",
        parsed.rows.len(),
        parsed.errors.len()
    ));

    Ok(1)
}
