use std::cmp::Reverse;
use std::collections::BTreeMap;

use laravel::mail;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use taskboard_core::models::{Project, Task, TimeEntry, User};
use taskboard_core::support::{calendar, time_report};

use crate::mail::{DigestProject, WeeklyDigestMail};

/// Mails everyone who logged time last week, Monday to Sunday in UTC, their total and their total
/// per project.
#[derive(Queueable)]
pub struct SendWeeklyDigests;

#[job]
impl SendWeeklyDigests {
    async fn handle(self) -> laravel::Result<()> {
        let week_start = calendar::start_of_week(laravel::time::today()).checked_sub(1.week())?;
        let week_end = calendar::end_of_week(week_start);

        let entries = TimeEntry::query()
            .filter(TimeEntry::spent_on.between(week_start, week_end))
            .with(TimeEntry::task.with(Task::project))
            .get()
            .await?;

        let mut minutes: BTreeMap<i64, BTreeMap<i64, (Project, i64)>> = BTreeMap::new();

        for entry in &entries {
            let project = &entry.task.project;

            minutes
                .entry(entry.user_id)
                .or_default()
                .entry(project.id)
                .or_insert_with(|| ((**project).clone(), 0))
                .1 += i64::from(entry.minutes);
        }

        let users = User::find_many(minutes.keys().copied().collect::<Vec<_>>()).await?;

        for user in &users {
            let Some(projects) = minutes.remove(&user.id) else {
                continue;
            };

            mail::to(user)
                .send(WeeklyDigestMail::new(week_start, digest_lines(projects.into_values())))
                .await?;
        }

        Ok(())
    }
}

/// Each project's line, most minutes first, then by name.
fn digest_lines(projects: impl Iterator<Item = (Project, i64)>) -> Vec<DigestProject> {
    let mut lines: Vec<DigestProject> = projects
        .map(|(project, minutes)| DigestProject {
            key: project.key,
            name: project.name,
            minutes,
            formatted: time_report::format(minutes),
        })
        .collect();

    lines.sort_by(|a, b| (Reverse(a.minutes), &a.name).cmp(&(Reverse(b.minutes), &b.name)));

    lines
}
