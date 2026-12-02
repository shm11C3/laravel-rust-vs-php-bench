use laravel::event;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use taskboard_core::events::{TaskAssigned, TaskCompleted, TaskCreated, TaskReopened};
use taskboard_core::models::{Label, Recurrence, Role, Task};

use crate::support::{member_of, organization_with, outsider, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/tasks/{}/completion", task.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn completing_moves_the_task_to_the_end_of_the_done_column(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let left_behind = task_in(&project, &columns[0]).await?;
    create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0 }).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    let task = Task::find_or_fail(task.id).await?;

    assert!(task.completed_at.is_some());
    assert_eq!(task.column_id, columns[2].id);
    assert_eq!(task.position, 1);
    assert_eq!(Task::find_or_fail(left_behind.id).await?.position, 0);
    events.assert_dispatched_times::<TaskCompleted>(1);
    events.assert_not_dispatched::<TaskCreated>();

    Ok(())
}

#[laravel::test]
async fn completing_a_completed_task_changes_nothing(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0 }).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .await
        .assert_redirect();

    assert_eq!(Task::find_or_fail(task.id).await?.completed_at, task.completed_at);
    events.assert_nothing_dispatched();

    Ok(())
}

#[laravel::test]
async fn completing_a_recurring_task_creates_the_next_one(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let assignee = member_of(&organization, Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let label = create!(Label::factory() { project: &project }).await?;
    let task = create!(Task::factory() {
        project: &project,
        column: &columns[1],
        number: 4,
        title: "Pay rent",
        description: "Monthly",
        assignee: &assignee,
        due_on: date(2026, 4, 30),
        estimate_minutes: 15,
        recurrence: Recurrence::Monthly,
        position: 0,
    })
    .await?;
    task.labels().attach(&label).await?;
    let events = event::fake();

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .await
        .assert_redirect();

    let next = Task::query()
        .filter(Task::id.ne(task.id))
        .with(Task::labels)
        .first_or_fail()
        .await?;

    assert_eq!(next.title, "Pay rent");
    assert_eq!(next.description.as_deref(), Some("Monthly"));
    assert_eq!(next.due_on, Some(date(2026, 5, 31)));
    assert_eq!(next.assignee_id, Some(assignee.id));
    assert_eq!(next.estimate_minutes, Some(15));
    assert_eq!(next.recurrence, Recurrence::Monthly);
    assert_eq!(next.column_id, columns[0].id);
    assert_eq!(next.labels[0].id, label.id);
    assert!(next.is_open());
    assert_eq!(next.parent_id, None);
    events.assert_dispatched_where::<TaskCreated>(|event| event.task_id == next.id);
    events.assert_dispatched_where::<TaskAssigned>(|event| event.task_id == next.id);

    Ok(())
}

#[laravel::test]
async fn recurring_tasks_without_a_due_date_count_from_today(app: Application) -> laravel::Result<()> {
    let (organization, mut member) = organization_with(Role::Member).await?;
    update!(member {
        timezone: "Pacific/Kiritimati"
    })
    .await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        recurrence: Recurrence::Daily,
        position: 0,
    })
    .await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .await
        .assert_redirect();

    let next = Task::query().filter(Task::id.ne(task.id)).first_or_fail().await?;

    assert_eq!(next.due_on, Some(member.today().tomorrow()?));

    Ok(())
}

#[laravel::test]
async fn reopening_moves_the_task_back_to_the_first_open_column(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    task_in(&project, &columns[0]).await?;
    let task = create!(Task::factory().completed() { project: &project, column: &columns[2], position: 0 }).await?;
    let events = event::fake();

    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    let task = Task::find_or_fail(task.id).await?;

    assert!(task.is_open());
    assert_eq!(task.column_id, columns[0].id);
    assert_eq!(task.position, 1);
    events.assert_dispatched_where::<TaskReopened>(|event| event.task_id == task.id);

    Ok(())
}

#[laravel::test]
async fn only_task_writers_can_complete_tasks(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&guest)
        .await
        .assert_forbidden();
    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}
