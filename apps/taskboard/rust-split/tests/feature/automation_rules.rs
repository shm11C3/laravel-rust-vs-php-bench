use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;
use taskboard_core::models::{
    ActionType, AutomationRule, ConditionField, ConditionOperator, Label, Role, RuleAction, RuleCondition, Trigger,
};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in, project_with_board};

fn rule_body(project_id: i64) -> Value {
    json!({
        "project_id": project_id,
        "name": "Escalate bugs",
        "trigger": "task_created",
        "conditions": [{ "field": "priority", "operator": "is", "value": "high" }],
        "actions": [{ "type": "set_priority", "value": "urgent" }],
        "enabled": true,
    })
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let rule = AutomationRule::factory().create().await?;

    app.get(format!("/organizations/{}/automation-rules", rule.organization_id))
        .await
        .assert_redirect_to("/login");
    app.post(format!("/organizations/{}/automation-rules", rule.organization_id))
        .inertia(rule_body(rule.project_id))
        .await
        .assert_redirect_to("/login");
    app.put(format!("/automation-rules/{}", rule.id))
        .inertia(rule_body(rule.project_id))
        .await
        .assert_redirect_to("/login");
    app.delete(format!("/automation-rules/{}", rule.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn only_admins_manage_rules(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let project = project_in(&organization).await?;
    let rule = create!(AutomationRule::factory() { organization: &organization, project: &project }).await?;
    let stranger = outsider().await?;

    app.get(format!("/organizations/{}/automation-rules", organization.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.post(format!("/organizations/{}/automation-rules", organization.id))
        .acting_as(&member)
        .inertia(rule_body(project.id))
        .await
        .assert_forbidden();
    app.delete(format!("/automation-rules/{}", rule.id))
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.get(format!("/organizations/{}/automation-rules", organization.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.put(format!("/automation-rules/{}", rule.id))
        .acting_as(&stranger)
        .inertia(rule_body(project.id))
        .await
        .assert_not_found();

    assert_eq!(AutomationRule::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_page_lists_rules_projects_and_members(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let label = create!(Label::factory() { project: &project, name: "bug" }).await?;
    let rule = create!(AutomationRule::factory() { organization: &organization, project: &project }).await?;
    AutomationRule::factory().create().await?;

    app.get(format!("/organizations/{}/automation-rules", organization.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("AutomationRules/Index")
        .equals("organization.id", organization.id)
        .has_count("rules", 1)
        .equals("rules.0.id", rule.id)
        .equals("rules.0.trigger", "task_created")
        .equals("rules.0.actions", json!([{ "type": "set_priority", "value": "high" }]))
        .equals("rules.0.project", json!({ "id": project.id, "name": project.name }))
        .has_count("projects", 1)
        .equals("projects.0.columns.0", json!({ "id": columns[0].id, "name": "To Do" }))
        .equals(
            "projects.0.labels",
            json!([{ "id": label.id, "name": "bug", "color": label.color }]),
        )
        .equals("members", json!([{ "id": admin.id, "name": admin.name }]));

    Ok(())
}

#[laravel::test]
async fn admins_can_create_rules(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let assignee = member_of(&organization, Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let label = create!(Label::factory() { project: &project }).await?;

    app.post(format!("/organizations/{}/automation-rules", organization.id))
        .acting_as(&admin)
        .inertia(json!({
            "project_id": project.id,
            "name": "Triage",
            "trigger": "task_moved",
            "conditions": [
                { "field": "column", "operator": "is", "value": columns[1].id },
                { "field": "label", "operator": "is_set", "value": label.id },
                { "field": "assignee", "operator": "is", "value": null },
            ],
            "actions": [
                { "type": "set_assignee", "value": assignee.id },
                { "type": "add_label", "value": label.id.to_string() },
                { "type": "post_comment", "value": "Picked up." },
            ],
        }))
        .await
        .assert_redirect_to(format!("/organizations/{}/automation-rules", organization.id));

    let rule = AutomationRule::query().first_or_fail().await?;

    assert_eq!(rule.organization_id, organization.id);
    assert_eq!(rule.project_id, project.id);
    assert_eq!(rule.trigger, Trigger::TaskMoved);
    assert!(rule.enabled);
    assert_eq!(
        rule.conditions.as_slice(),
        [
            RuleCondition {
                field: ConditionField::Column,
                operator: ConditionOperator::Is,
                value: json!(columns[1].id),
            },
            RuleCondition {
                field: ConditionField::Label,
                operator: ConditionOperator::IsSet,
                value: Value::Null,
            },
            RuleCondition {
                field: ConditionField::Assignee,
                operator: ConditionOperator::Is,
                value: Value::Null,
            },
        ]
    );
    assert_eq!(
        rule.actions.as_slice(),
        [
            RuleAction {
                kind: ActionType::SetAssignee,
                value: json!(assignee.id),
            },
            RuleAction {
                kind: ActionType::AddLabel,
                value: json!(label.id),
            },
            RuleAction {
                kind: ActionType::PostComment,
                value: json!("Picked up."),
            },
        ]
    );

    Ok(())
}

#[laravel::test]
async fn rules_and_their_values_are_validated(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, _) = project_with_board(&organization).await?;
    let (_, foreign_columns) = project_with_board(&organization).await?;
    let (other_organization, _) = organization_with(Role::Owner).await?;
    let foreign_project = project_in(&other_organization).await?;
    let url = format!("/organizations/{}/automation-rules", organization.id);
    let stranger = outsider().await?;

    let cases = [
        (json!({ "name": "" }), "name"),
        (json!({ "trigger": "task_deleted" }), "trigger"),
        (json!({ "project_id": foreign_project.id }), "project_id"),
        (json!({ "actions": [] }), "actions"),
        (
            json!({ "conditions": [{ "field": "colour", "operator": "is", "value": 1 }] }),
            "conditions.0.field",
        ),
        (
            json!({ "conditions": [{ "field": "priority", "operator": "is", "value": "asap" }] }),
            "conditions.0.value",
        ),
        (
            json!({ "conditions": [
                { "field": "priority", "operator": "is", "value": "low" },
                { "field": "column", "operator": "is_not", "value": foreign_columns[0].id },
            ] }),
            "conditions.1.value",
        ),
        (
            json!({ "conditions": [{ "field": "assignee", "operator": "is", "value": stranger.id }] }),
            "conditions.0.value",
        ),
        (
            json!({ "actions": [{ "type": "add_label", "value": 0 }] }),
            "actions.0.value",
        ),
        (
            json!({ "actions": [{ "type": "set_priority", "value": "high" }, { "type": "post_comment", "value": "" }] }),
            "actions.1.value",
        ),
        (
            json!({ "actions": [{ "type": "post_comment", "value": "x".repeat(1001) }] }),
            "actions.0.value",
        ),
        (
            json!({ "actions": [{ "type": "move_to_column", "value": null }] }),
            "actions.0.value",
        ),
    ];

    for (changes, field) in cases {
        let mut body = rule_body(project.id);

        for (key, value) in changes.as_object().into_iter().flatten() {
            body[key] = value.clone();
        }

        app.post(&url)
            .acting_as(&admin)
            .from(&url)
            .inertia(body)
            .await
            .assert_redirect_back()
            .assert_invalid(&[field]);
    }

    assert_eq!(AutomationRule::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn updating_a_rule_keeps_enabled_unless_sent(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    let rule = create!(AutomationRule::factory() {
        organization: &organization,
        project: &project,
        enabled: false,
        conditions: Json(vec![]),
    })
    .await?;
    let mut body = rule_body(project.id);

    body.as_object_mut().map(|body| body.remove("enabled"));

    app.put(format!("/automation-rules/{}", rule.id))
        .acting_as(&admin)
        .inertia(body)
        .await
        .assert_redirect_to(format!("/organizations/{}/automation-rules", organization.id));

    let updated = AutomationRule::find_or_fail(rule.id).await?;

    assert_eq!(updated.name, "Escalate bugs");
    assert!(!updated.enabled);
    assert_eq!(updated.conditions.len(), 1);

    app.put(format!("/automation-rules/{}", rule.id))
        .acting_as(&admin)
        .inertia(rule_body(project.id))
        .await
        .assert_redirect();

    assert!(AutomationRule::find_or_fail(rule.id).await?.enabled);

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_rules(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let project = project_in(&organization).await?;
    let rule = create!(AutomationRule::factory() { organization: &organization, project: &project }).await?;

    app.delete(format!("/automation-rules/{}", rule.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/organizations/{}/automation-rules", organization.id));

    app.assert_model_missing(&rule).await;

    Ok(())
}
