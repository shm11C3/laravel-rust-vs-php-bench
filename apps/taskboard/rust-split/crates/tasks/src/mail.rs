use laravel::mail::Mailable;
use laravel::prelude::*;
use taskboard_core::models::Project;
use taskboard_core::support::import::RowError;

use crate::handlers::projects;

#[derive(Mailable)]
#[mail(subject = "Your {project_key} task import finished", view = "mail.import-finished")]
pub struct ImportFinishedMail {
    pub project_key: String,
    pub project_name: String,
    pub created: usize,
    pub problems: Vec<RowError>,
    pub tasks_url: String,
}

impl ImportFinishedMail {
    /// How many tasks the import created, and the problems with the rows it skipped, by line.
    pub fn new(project: &Project, created: usize, problems: Vec<RowError>) -> laravel::Result<Self> {
        Ok(Self {
            project_key: project.key.clone(),
            project_name: project.name.clone(),
            created,
            problems,
            tasks_url: route!(projects::tasks::index, project)?,
        })
    }
}
