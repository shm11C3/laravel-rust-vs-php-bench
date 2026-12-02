use laravel::mail::Mailable;
use laravel::prelude::*;
use laravel::time::civil::Date;
use taskboard_core::models::{Comment, Project, Task, User};
use taskboard_tasks::handlers::tasks;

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
