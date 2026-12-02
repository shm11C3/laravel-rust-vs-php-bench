use laravel::mail::{Attachment, Mailable};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::http::handlers::{invitations, projects, tasks};
use crate::models::{Comment, Invitation, Organization, Project, Role, Task, User};
use crate::support::import::RowError;
use crate::support::{calendar, time_report};

#[derive(Mailable)]
#[mail(subject = "You're invited to join {organization_name}", view = "mail.invitation")]
pub struct InvitationMail {
    pub organization_name: String,
    pub inviter_name: String,
    pub role: Role,
    pub accept_url: String,
    pub expires_at: Timestamp,
}

impl InvitationMail {
    pub fn new(invitation: &Invitation, organization: &Organization, inviter: &User) -> laravel::Result<Self> {
        Ok(Self {
            organization_name: organization.name.clone(),
            inviter_name: inviter.name.clone(),
            role: invitation.role,
            accept_url: route!(invitations::show, invitation)?,
            expires_at: invitation.expires_at,
        })
    }
}

#[derive(Mailable)]
#[mail(subject = "{actor_name} assigned you to {task_key}", view = "mail.task-assigned")]
pub struct TaskAssignedMail {
    pub task_key: String,
    pub task_title: String,
    pub actor_name: String,
    pub task_url: String,
}

impl TaskAssignedMail {
    pub fn new(task: &Task, project: &Project, actor: &User) -> laravel::Result<Self> {
        Ok(Self {
            task_key: task.key(project),
            task_title: task.title.clone(),
            actor_name: actor.name.clone(),
            task_url: route!(tasks::show, task)?,
        })
    }
}

#[derive(Mailable)]
#[mail(subject = "{author_name} mentioned you on {task_key}", view = "mail.mentioned")]
pub struct MentionedMail {
    pub task_key: String,
    pub task_title: String,
    pub author_name: String,
    pub excerpt: String,
    pub task_url: String,
}

impl MentionedMail {
    pub fn new(comment: &Comment, task: &Task, project: &Project, author: &User) -> laravel::Result<Self> {
        Ok(Self {
            task_key: task.key(project),
            task_title: task.title.clone(),
            author_name: author.name.clone(),
            excerpt: comment.excerpt(),
            task_url: route!(tasks::show, task)?,
        })
    }
}

#[derive(Mailable)]
#[mail(subject = "{task_key} is due tomorrow", view = "mail.due-reminder")]
pub struct DueReminderMail {
    pub task_key: String,
    pub task_title: String,
    pub due_on: Option<Date>,
    pub task_url: String,
}

impl DueReminderMail {
    pub fn new(task: &Task, project: &Project) -> laravel::Result<Self> {
        Ok(Self {
            task_key: task.key(project),
            task_title: task.title.clone(),
            due_on: task.due_on,
            task_url: route!(tasks::show, task)?,
        })
    }
}

/// One project's line in the weekly digest.
#[derive(Clone, Debug, Serialize)]
pub struct DigestProject {
    pub key: String,
    pub name: String,
    pub minutes: i64,
    pub formatted: String,
}

#[derive(Mailable)]
#[mail(subject = "Your week on Taskboard: {total}", view = "mail.weekly-digest")]
pub struct WeeklyDigestMail {
    pub week_start: Date,
    pub week_end: Date,
    pub total_minutes: i64,
    pub total: String,
    pub projects: Vec<DigestProject>,
}

impl WeeklyDigestMail {
    /// The digest for the week starting `week_start`, with each project's minutes, most first.
    pub fn new(week_start: Date, projects: Vec<DigestProject>) -> Self {
        let total_minutes = projects.iter().map(|project| project.minutes).sum();

        Self {
            week_start,
            week_end: calendar::end_of_week(week_start),
            total_minutes,
            total: time_report::format(total_minutes),
            projects,
        }
    }
}

#[derive(Mailable)]
#[mail(subject = "Your {project_key} task export is ready", view = "mail.export-ready")]
pub struct ExportReadyMail {
    pub project_key: String,
    pub project_name: String,
    pub path: String,
    pub filename: String,
    #[mail(attach)]
    pub csv: Attachment,
}

impl ExportReadyMail {
    /// Attaches the export stored at `path` on the local disk.
    pub fn new(project: &Project, path: &str) -> Self {
        let filename = path.rsplit('/').next().unwrap_or(path).to_owned();

        Self {
            project_key: project.key.clone(),
            project_name: project.name.clone(),
            path: path.to_owned(),
            csv: Attachment::from_storage_disk("local", path)
                .name(&filename)
                .content_type("text/csv"),
            filename,
        }
    }
}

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

/// How long the framework's password reset and email verification links work.
const LINK_MINUTES: u64 = 60;

#[derive(Mailable)]
#[mail(subject = "Reset your password", view = "mail.password-reset")]
pub struct PasswordResetMail {
    pub name: String,
    pub url: String,
    pub minutes: u64,
}

impl PasswordResetMail {
    pub fn new(user: &User, url: String) -> Self {
        Self {
            name: user.name.clone(),
            url,
            minutes: LINK_MINUTES,
        }
    }
}

#[derive(Mailable)]
#[mail(subject = "Verify your email address", view = "mail.verify-email")]
pub struct VerifyEmailMail {
    pub name: String,
    pub email: String,
    pub url: String,
    pub minutes: u64,
}

impl VerifyEmailMail {
    pub fn new(user: &User, url: String) -> Self {
        Self {
            name: user.name.clone(),
            email: user.email.clone(),
            url,
            minutes: LINK_MINUTES,
        }
    }
}
