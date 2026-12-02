use laravel::event::{Event, listener};
use taskboard_core::events::{TaskCompleted, TaskCreated, TaskMoved};
use taskboard_core::models::Trigger;
use taskboard_domain::actions;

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
