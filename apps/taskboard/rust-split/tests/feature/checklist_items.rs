use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{ChecklistItem, Role, Task};

use crate::support::{InertiaVisit, organization_with, outsider, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let item = ChecklistItem::factory().create().await?;

    app.post(format!("/tasks/{}/checklist-items", item.task_id))
        .inertia(json!({ "body": "Step" }))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/checklist-items/{}", item.id))
        .inertia(json!({ "is_done": true }))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/checklist-items/{}", item.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn members_can_add_items_to_the_end(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    create!(ChecklistItem::factory() { task: &task, position: 0 }).await?;

    app.post(format!("/tasks/{}/checklist-items", task.id))
        .acting_as(&member)
        .inertia(json!({ "body": "Write tests" }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    app.assert_database_has(
        "checklist_items",
        json!({ "task_id": task.id, "body": "Write tests", "position": 1, "is_done": false }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn checklist_input_is_validated(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let item = create!(ChecklistItem::factory() { task: &task }).await?;
    let from = format!("/tasks/{}", task.id);

    app.post(format!("/tasks/{}/checklist-items", task.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "body": "x".repeat(501) }))
        .await
        .assert_redirect_back_with_errors(&["body"]);
    app.put(format!("/checklist-items/{}", item.id))
        .acting_as(&member)
        .from(&from)
        .inertia(json!({ "body": "", "is_done": "maybe" }))
        .await
        .assert_redirect_back_with_errors(&["body", "is_done"]);

    Ok(())
}

#[laravel::test]
async fn updates_change_only_the_fields_sent(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let item = create!(ChecklistItem::factory() { task: &task, body: "Review" }).await?;

    app.put(format!("/checklist-items/{}", item.id))
        .acting_as(&member)
        .inertia(json!({ "is_done": true }))
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    let item = ChecklistItem::find_or_fail(item.id).await?;

    assert!(item.is_done);
    assert_eq!(item.body, "Review");

    Ok(())
}

#[laravel::test]
async fn deleting_an_item_closes_the_gap(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let first = create!(ChecklistItem::factory() { task: &task, position: 0 }).await?;
    let middle = create!(ChecklistItem::factory() { task: &task, position: 1 }).await?;
    let last = create!(ChecklistItem::factory() { task: &task, position: 2 }).await?;

    app.delete(format!("/checklist-items/{}", middle.id))
        .acting_as(&member)
        .await
        .assert_redirect_to(format!("/tasks/{}", task.id));

    app.assert_model_missing(&middle).await;
    assert_eq!(ChecklistItem::find_or_fail(first.id).await?.position, 0);
    assert_eq!(ChecklistItem::find_or_fail(last.id).await?.position, 1);

    Ok(())
}

#[laravel::test]
async fn guests_and_outsiders_cannot_change_checklists(app: Application) -> laravel::Result<()> {
    let (organization, guest) = organization_with(Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task: Task = task_in(&project, &columns[0]).await?;
    let item = create!(ChecklistItem::factory() { task: &task }).await?;

    app.post(format!("/tasks/{}/checklist-items", task.id))
        .acting_as(&guest)
        .inertia(json!({ "body": "Step" }))
        .await
        .assert_forbidden();
    app.put(format!("/checklist-items/{}", item.id))
        .acting_as(&guest)
        .inertia(json!({ "is_done": true }))
        .await
        .assert_forbidden();
    app.delete(format!("/checklist-items/{}", item.id))
        .acting_as(&outsider().await?)
        .await
        .assert_not_found();

    Ok(())
}
