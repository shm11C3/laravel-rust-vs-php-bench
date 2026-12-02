use laravel::db;
use laravel::mail;
use laravel::model::create;
use laravel::queue::{Queueable, job};
use laravel::storage;
use laravel::validation::InvalidInput;

use crate::actions::tasks::{self, Draft};
use crate::mail::{ImportFailedMail, ImportFinishedMail};
use crate::models::{Label, Project, Task, User};
use crate::support::import::{self, DEFAULT_LABEL_COLOR, ImportedRow, RowError};

/// Creates a task in the project's first column for every valid row of an uploaded CSV, then
/// mails the requester how many were created and what was wrong with the rest. The upload is
/// removed once it's been read.
#[derive(Queueable)]
pub struct ImportTasks {
    pub project: Project,
    pub requester: User,
    /// The uploaded file on the local disk.
    pub path: String,
}

impl ImportTasks {
    /// Where uploads wait on the local disk for their import.
    pub const DIRECTORY: &str = "imports";
}

// A 2 MB file can hold tens of thousands of rows, each created as the task form would...
#[job(timeout = 10.minutes())]
impl ImportTasks {
    async fn handle(self) -> laravel::Result<()> {
        let disk = storage::disk("local")?;
        let contents = disk.get(&self.path).await?;
        let assignees = self.project.assignee_ids_by_email().await?;

        let parsed = import::parse(&import::decode(&contents), &assignees);
        let mut problems = parsed.errors;
        let mut created = 0;

        for row in parsed.rows {
            let line = row.line;

            match self.create(row).await {
                Ok(_) => created += 1,
                Err(error) => {
                    let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
                        return Err(error);
                    };

                    problems.push(RowError::new(line, first_message(invalid)));
                }
            }
        }

        problems.sort_by_key(|problem| problem.line);

        tracing::info!(
            project_id = self.project.id,
            requester_id = self.requester.id,
            created,
            problems = problems.len(),
            "imported tasks"
        );

        disk.delete(&self.path).await?;

        mail::to(&self.requester)
            .send(ImportFinishedMail::new(&self.project, created, problems)?)
            .await?;

        Ok(())
    }

    /// Removes the upload and tells the requester the import didn't run, so a crashed import
    /// isn't met with silence. Rows already imported stay.
    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        storage::disk("local")?.delete(&self.path).await?;

        mail::to(&self.requester)
            .send(ImportFailedMail::new(&self.project)?)
            .await?;

        Ok(())
    }
}

impl ImportTasks {
    /// Creates the row's task as the task form would. Labels the project doesn't have yet are
    /// created with it, and dropped again when the task can't be, such as when the first column
    /// is at its WIP limit.
    async fn create(&self, row: ImportedRow) -> laravel::Result<Task> {
        Box::pin(db::transaction(async move |_| {
            let mut label_ids = Vec::with_capacity(row.labels.len());

            for name in &row.labels {
                let label = Label::first_or_create(
                    Label::project_id.eq(self.project.id) & Label::name.eq(name),
                    create!(Label {
                        color: DEFAULT_LABEL_COLOR,
                        ..
                    }),
                )
                .await?;

                label_ids.push(label.id);
            }

            let draft = Draft {
                title: row.title,
                description: row.description,
                priority: row.priority,
                assignee_id: row.assignee_id,
                due_on: row.due_on,
                estimate_minutes: row.estimate_minutes,
                label_ids,
                ..Draft::default()
            };

            tasks::add(&self.project, None, &self.requester, draft).await
        }))
        .await
    }
}

fn first_message(invalid: &InvalidInput) -> String {
    invalid
        .errors()
        .values()
        .flatten()
        .next()
        .cloned()
        .unwrap_or_else(|| invalid.to_string())
}
