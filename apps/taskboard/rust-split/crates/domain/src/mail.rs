use laravel::mail::{Attachment, Mailable};
use laravel::time::civil::Date;
use serde::Serialize;
use taskboard_core::models::{Project, User};
use taskboard_core::support::{calendar, time_report};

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
