use laravel::mail;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use taskboard_core::models::{NotificationKind, Project, Task, Trigger, UserNotification};
use taskboard_domain::actions;

use crate::mail::DueReminderMail;

/// Reminds the assignees of open tasks due tomorrow, where each assignee lives, and runs the
/// `due_soon` automation rules for those tasks on the assignee's behalf. Archived projects are
/// skipped.
#[derive(Queueable)]
pub struct SendDueReminders;

#[job]
impl SendDueReminders {
    async fn handle(self) -> laravel::Result<()> {
        let today = laravel::time::today();
        let active = Project::query()
            .filter(Project::archived_at.is_null())
            .select_column(Project::id);

        // Across timezones, someone's tomorrow falls between today and the day after tomorrow in UTC.
        let candidates = Task::query()
            .filter(Task::completed_at.is_null() & Task::assignee_id.is_not_null())
            .filter(Task::due_on.between(today, today.checked_add(2.days())?))
            .filter(Task::project_id.is_in(active))
            .with((Task::project, Task::assignee))
            .order_by(Task::id)
            .get()
            .await?;

        for task in &candidates {
            let Some(assignee) = task.assignee.as_ref() else {
                continue;
            };

            if task.due_on != Some(assignee.today().checked_add(1.day())?) {
                continue;
            }

            UserNotification::send(assignee.id, NotificationKind::DueSoon, task, &task.project, None, None).await?;

            mail::to(assignee)
                .send(DueReminderMail::new(task, &task.project)?)
                .await?;

            actions::automation::run(Trigger::DueSoon, task.id, assignee.id).await?;
        }

        Ok(())
    }
}
