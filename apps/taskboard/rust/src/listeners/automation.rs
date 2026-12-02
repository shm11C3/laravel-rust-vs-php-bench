use laravel::event::{Event, listener};

use crate::actions;
use crate::events::{TaskCompleted, TaskCreated, TaskMoved};
use crate::models::Trigger;

#[listener]
pub async fn task_created(event: Event<TaskCreated>) -> laravel::Result<()> {
    actions::automation::run(Trigger::TaskCreated, event.task_id, event.user_id).await
}

#[listener]
pub async fn task_moved(event: Event<TaskMoved>) -> laravel::Result<()> {
    actions::automation::run(Trigger::TaskMoved, event.task_id, event.user_id).await
}

#[listener]
pub async fn task_completed(event: Event<TaskCompleted>) -> laravel::Result<()> {
    actions::automation::run(Trigger::TaskCompleted, event.task_id, event.user_id).await
}
