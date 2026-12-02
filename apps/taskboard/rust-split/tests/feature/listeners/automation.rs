use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;
use taskboard_core::events::{TaskCompleted, TaskCreated};
use taskboard_core::models::{
    ActionType, AutomationRule, Comment, ConditionField, ConditionOperator, Label, Priority, Project, Role, RuleAction,
    RuleCondition, Task, Trigger,
};
use taskboard_listeners::listeners::automation;

use crate::support::{InertiaVisit, member_of, organization_with, project_with_board, task_in};

fn when(field: ConditionField, operator: ConditionOperator, value: Value) -> RuleCondition {
    RuleCondition { field, operator, value }
}

fn then(kind: ActionType, value: Value) -> RuleAction {
    RuleAction { kind, value }
}

async fn rule(
    project: &Project,
    trigger: Trigger,
    conditions: Vec<RuleCondition>,
    actions: Vec<RuleAction>,
) -> laravel::Result<AutomationRule> {
    create!(AutomationRule::factory() {
        organization_id: project.organization_id,
        project,
        trigger,
        conditions: Json(conditions),
        actions: Json(actions),
        enabled: true,
    })
    .await
}

fn created(task: &Task, user_id: i64) -> TaskCreated {
    TaskCreated {
        task_id: task.id,
        project_id: task.project_id,
        user_id,
    }
}

#[laravel::test]
async fn matching_rules_run_their_actions_in_order(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let assignee = member_of(&organization, Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let label = create!(Label::factory() { project: &project }).await?;
    let task = task_in(&project, &columns[0]).await?;

    rule(
        &project,
        Trigger::TaskCreated,
        vec![
            when(ConditionField::Priority, ConditionOperator::Is, json!("none")),
            when(ConditionField::Assignee, ConditionOperator::IsNotSet, Value::Null),
        ],
        vec![
            then(ActionType::SetPriority, json!("urgent")),
            then(ActionType::AddLabel, json!(label.id)),
            then(ActionType::SetAssignee, json!(assignee.id)),
            then(ActionType::PostComment, json!("Triaged automatically.")),
        ],
    )
    .await?;

    app.listener(automation::task_created, created(&task, member.id))
        .await?;

    let task = Task::find_or_fail(task.id).await?;
    let comment = Comment::query()
        .filter(Comment::task_id.eq(task.id))
        .first_or_fail()
        .await?;

    assert_eq!(task.priority, Priority::Urgent);
    assert_eq!(task.labels().pluck(Label::id).await?, [label.id]);
    assert_eq!(task.assignee_id, Some(assignee.id));
    assert_eq!(comment.body, "Triaged automatically.");
    assert_eq!(comment.user_id, member.id);

    Ok(())
}

#[laravel::test]
async fn rules_that_dont_match_or_dont_apply_do_nothing(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let (other, _) = project_with_board(&organization).await?;
    let task = task_in(&project, &columns[0]).await?;
    let raise = vec![then(ActionType::SetPriority, json!("high"))];

    rule(
        &project,
        Trigger::TaskCreated,
        vec![when(
            ConditionField::Column,
            ConditionOperator::Is,
            json!(columns[1].id),
        )],
        raise.clone(),
    )
    .await?;
    rule(&project, Trigger::TaskCompleted, vec![], raise.clone()).await?;
    rule(&other, Trigger::TaskCreated, vec![], raise.clone()).await?;
    create!(AutomationRule::factory() {
        organization_id: organization.id,
        project: &project,
        trigger: Trigger::TaskCreated,
        actions: Json(raise),
        enabled: false,
    })
    .await?;

    app.listener(automation::task_created, created(&task, member.id))
        .await?;

    assert_eq!(Task::find_or_fail(task.id).await?.priority, Priority::None);

    Ok(())
}

#[laravel::test]
async fn actions_whose_targets_are_gone_are_skipped(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let guest = member_of(&organization, Role::Guest).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let (other, other_columns) = project_with_board(&organization).await?;
    let foreign_label = create!(Label::factory() { project: &other }).await?;
    let task = task_in(&project, &columns[0]).await?;

    rule(
        &project,
        Trigger::TaskCompleted,
        vec![],
        vec![
            then(ActionType::SetAssignee, json!(guest.id)),
            then(ActionType::AddLabel, json!(foreign_label.id)),
            then(ActionType::MoveToColumn, json!(other_columns[1].id)),
        ],
    )
    .await?;

    app.listener(
        automation::task_completed,
        TaskCompleted {
            task_id: task.id,
            project_id: project.id,
            user_id: member.id,
        },
    )
    .await?;

    let task = Task::find_or_fail(task.id).await?;

    assert_eq!(task.assignee_id, None);
    assert_eq!(task.labels().count().await?, 0);
    assert_eq!(task.column_id, columns[0].id);

    Ok(())
}

/// A rule's move starts one more round of rules, whose own moves start no further round.
#[laravel::test]
async fn rules_chain_one_level_deep(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let review =
        create!(taskboard_core::models::Column::factory() { project: &project, name: "Review", position: 3 }).await?;

    rule(
        &project,
        Trigger::TaskMoved,
        vec![when(ConditionField::Column, ConditionOperator::Is, json!(review.id))],
        vec![then(ActionType::SetPriority, json!("urgent"))],
    )
    .await?;
    rule(
        &project,
        Trigger::TaskCreated,
        vec![],
        vec![then(ActionType::MoveToColumn, json!(columns[1].id))],
    )
    .await?;
    rule(
        &project,
        Trigger::TaskMoved,
        vec![when(
            ConditionField::Column,
            ConditionOperator::Is,
            json!(columns[1].id),
        )],
        vec![
            then(ActionType::PostComment, json!("Started.")),
            then(ActionType::MoveToColumn, json!(review.id)),
        ],
    )
    .await?;

    app.post(format!("/projects/{}/tasks", project.id))
        .acting_as(&member)
        .inertia(json!({ "title": "Chained" }))
        .await
        .assert_redirect();

    let task = Task::query()
        .filter(Task::project_id.eq(project.id))
        .first_or_fail()
        .await?;

    assert_eq!(task.column_id, review.id);
    assert_eq!(task.priority, Priority::None);
    assert_eq!(task.comments().count().await?, 1);

    Ok(())
}
