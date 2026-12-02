use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::events::TaskAssigned;
use taskboard_core::models::{Role, Task};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.put(format!("/tasks/{}/assignment", task.id))
        .inertia(json!({ "assignee_id": null }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_can_assign_and_unassign_tasks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let assignee = member_of(&organization, Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let events = event::fake();

    app.put(format!("/tasks/{}/assignment", task.id))
        .acting_as(&member)
        .inertia(json!({ "assignee_id": assignee.id }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    assert_eq!(Task::find_or_fail(task.id).await?.assignee_id, Some(assignee.id));
    events.assert_dispatched_where::<TaskAssigned>(|event| {
        event.from.is_none() && event.to == Some(assignee.id) && event.user_id == member.id
    });

    app.put(format!("/tasks/{}/assignment", task.id))
        .acting_as(&member)
        .inertia(json!({ "assignee_id": null }))
        .await
        .assert_redirect();

    assert_eq!(Task::find_or_fail(task.id).await?.assignee_id, None);
    events.assert_dispatched_where::<TaskAssigned>(|event| event.from == Some(assignee.id) && event.to.is_none());

    Ok(())
}

#[laravel::test]
async fn keeping_the_same_assignee_announces_nothing(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task =
        create!(Task::factory() { project: &project, column: &columns[0], assignee: &member, position: 0 }).await?;
    let events = event::fake();

    app.put(format!("/tasks/{}/assignment", task.id))
        .acting_as(&member)
        .inertia(json!({ "assignee_id": member.id }))
        .await
        .assert_redirect();

    events.assert_not_dispatched::<TaskAssigned>();

    Ok(())
}

#[laravel::test]
async fn assignees_must_be_members_who_can_do_work(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let guest = member_of(&organization, Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let from = format!("/tasks/{}", task.id);

    for assignee in [guest.id, outsider().await?.id] {
        app.put(format!("/tasks/{}/assignment", task.id))
            .acting_as(&member)
            .from(&from)
            .inertia(json!({ "assignee_id": assignee }))
            .await
            .assert_redirect_back_with_errors(&["assignee_id"]);
    }

    app.put(format!("/tasks/{}/assignment", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "assignee_id": "someone" }))
        .await
        .assert_redirect_back_with_errors(&["assignee_id"]);

    Ok(())
}

#[laravel::test]
async fn guests_and_outsiders_cannot_assign_tasks(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;

    app.put(format!("/tasks/{}/assignment", task.id))
        .acting_as(&guest)
        .inertia(json!({ "assignee_id": null }))
        .await
        .assert_forbidden();
    app.put(format!("/tasks/{}/assignment", task.id))
        .acting_as(&outsider().await?)
        .inertia(json!({ "assignee_id": null }))
        .await
        .assert_not_found();

    Ok(())
}
