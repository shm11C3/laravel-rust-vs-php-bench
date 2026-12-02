use std::collections::HashSet;

use laravel::db::{self, Json};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};
use serde::Serialize;
use serde_json::{Value, json};
use taskboard_core::models::{
    ActionType, AuditLog, AutomationRule, Column, ConditionField, ConditionOperator, Label, LabelRef, Membership,
    Organization, OrganizationPolicy, Project, RuleAction, RuleCondition, Trigger, User, UserRef,
};
use taskboard_core::support::automation::{self, RuleTargets};
use taskboard_core::support::changes::Changes;
use taskboard_http::resources::ColumnRef;

/// A rule as the form sends it. What each condition's or action's `value` must be depends on its
/// field or type, so those values are checked once the organization is known.
#[laravel::input]
#[validate(authenticated)]
pub struct RuleForm {
    #[validate(required)]
    project_id: i64,
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required)]
    trigger: Trigger,
    #[validate(present, max_items(20))]
    conditions: Vec<ConditionInput>,
    #[validate(required, max_items(20))]
    actions: Vec<ActionInput>,
    enabled: Option<bool>,
}

#[laravel::input]
pub struct ConditionInput {
    #[validate(required)]
    field: ConditionField,
    #[validate(required)]
    operator: ConditionOperator,
    #[serde(default)]
    value: Value,
}

#[laravel::input]
pub struct ActionInput {
    #[serde(rename = "type")]
    #[validate(required)]
    kind: ActionType,
    #[serde(default)]
    value: Value,
}

/// A rule whose values all check out.
struct CheckedRule {
    project_id: i64,
    name: String,
    trigger: Trigger,
    conditions: Vec<RuleCondition>,
    actions: Vec<RuleAction>,
    enabled: Option<bool>,
}

#[derive(Serialize)]
struct RuleRow {
    #[serde(flatten)]
    rule: AutomationRule,
    project: ProjectRef,
}

#[derive(Serialize)]
struct ProjectRef {
    id: i64,
    name: String,
}

#[derive(Serialize)]
struct RuleProject {
    id: i64,
    name: String,
    columns: Vec<ColumnRef>,
    labels: Vec<LabelRef>,
}

impl RuleForm {
    /// Checks the project and every value against the organization, reporting each problem under
    /// its field, such as `conditions.0.value`.
    async fn check(self, organization: &Organization) -> laravel::Result<CheckedRule> {
        let mut errors = InvalidInput::new();
        let project = organization
            .projects()
            .filter(Project::id.eq(self.project_id))
            .first()
            .await?;

        if project.is_none() {
            errors.add("project_id", "Choose one of the organization's projects.");
        }

        let targets = targets(organization, project.as_ref()).await?;

        let conditions: Vec<RuleCondition> = self
            .conditions
            .into_iter()
            .enumerate()
            .map(|(index, condition)| {
                let value =
                    automation::condition_value(condition.field, condition.operator, &condition.value, &targets)
                        .unwrap_or_else(|message| {
                            errors.add(format!("conditions.{index}.value"), message);
                            Value::Null
                        });

                RuleCondition {
                    field: condition.field,
                    operator: condition.operator,
                    value,
                }
            })
            .collect();

        let actions: Vec<RuleAction> = self
            .actions
            .into_iter()
            .enumerate()
            .map(|(index, action)| {
                let value = automation::action_value(action.kind, &action.value, &targets).unwrap_or_else(|message| {
                    errors.add(format!("actions.{index}.value"), message);
                    Value::Null
                });

                RuleAction {
                    kind: action.kind,
                    value,
                }
            })
            .collect();

        if !errors.is_empty() {
            return Err(errors.into());
        }

        Ok(CheckedRule {
            project_id: self.project_id,
            name: self.name,
            trigger: self.trigger,
            conditions,
            actions,
            enabled: self.enabled,
        })
    }
}

pub async fn index(Authenticated(user): Authenticated<User>, organization: Organization) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let rules: Vec<RuleRow> = organization
        .automation_rules()
        .with(AutomationRule::project)
        .order_by(AutomationRule::id)
        .get()
        .await?
        .into_iter()
        .map(|rule| RuleRow {
            project: ProjectRef {
                id: rule.project.id,
                name: rule.project.name.clone(),
            },
            rule,
        })
        .collect();

    let projects: Vec<RuleProject> = organization
        .projects()
        .with((Project::columns, Project::labels))
        .order_by(Project::name)
        .order_by(Project::id)
        .get()
        .await?
        .iter()
        .map(rule_project)
        .collect();

    let members = UserRef::members_of(organization.id).await?;

    Ok(inertia::render(
        "AutomationRules/Index",
        props! { organization, rules, projects, members },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    organization: Organization,
    input: ValidRequest<RuleForm>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();

    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let rule = input.check(&organization).await?;

    db::transaction(async |_| {
        let rule = create!(AutomationRule {
            organization: &organization,
            project_id: rule.project_id,
            name: rule.name,
            trigger: rule.trigger,
            conditions: Json(rule.conditions),
            actions: Json(rule.actions),
            enabled: rule.enabled.unwrap_or(true),
        })
        .await?;

        AuditLog::record(&request, &rule, "created", json!({ "name": rule.name })).await?;

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &organization).with("success", "Rule created."))
}

/// Leaving `enabled` out keeps the rule's current setting.
pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut automation_rule: AutomationRule,
    input: ValidRequest<RuleForm>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    let organization = Organization::find_or_fail(automation_rule.organization_id).await?;

    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let rule = input.check(&organization).await?;
    let enabled = rule.enabled.unwrap_or(automation_rule.enabled);
    let before = automation_rule.clone();

    db::transaction(async |_| {
        update!(automation_rule {
            project_id: rule.project_id,
            name: rule.name,
            trigger: rule.trigger,
            conditions: Json(rule.conditions),
            actions: Json(rule.actions),
            enabled,
        })
        .await?;

        let after = &automation_rule;
        let mut changes = Changes::default();

        changes.record("project_id", &before.project_id, &after.project_id)?;
        changes.record("name", &before.name, &after.name)?;
        changes.record("trigger", &before.trigger, &after.trigger)?;
        changes.record("conditions", &before.conditions, &after.conditions)?;
        changes.record("actions", &before.actions, &after.actions)?;
        changes.record("enabled", &before.enabled, &after.enabled)?;

        if !changes.is_empty() {
            changes.note("name", &after.name)?;

            AuditLog::record(&request, after, "updated", changes).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index, &organization).with("success", "Rule updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    automation_rule: AutomationRule,
    request: Request,
) -> laravel::Result<Redirect> {
    let organization = Organization::find_or_fail(automation_rule.organization_id).await?;

    user.authorize(OrganizationPolicy::manage, &organization).await?;

    db::transaction(async |_| {
        let changes = json!({ "name": automation_rule.name });

        AuditLog::record(&request, &automation_rule, "deleted", changes).await?;

        automation_rule.delete().await
    })
    .await?;

    Ok(redirect!(index, &organization).with("success", "Rule deleted."))
}

async fn targets(organization: &Organization, project: Option<&Project>) -> laravel::Result<RuleTargets> {
    let member_ids = Membership::query()
        .filter(Membership::organization_id.eq(organization.id))
        .pluck(Membership::user_id)
        .await?;

    let Some(project) = project else {
        return Ok(RuleTargets {
            member_ids: member_ids.into_iter().collect(),
            ..RuleTargets::default()
        });
    };

    let label_ids = project.labels().pluck(Label::id).await?;
    let column_ids = project.columns().pluck(Column::id).await?;

    Ok(RuleTargets {
        label_ids: Some(label_ids.into_iter().collect::<HashSet<_>>()),
        column_ids: Some(column_ids.into_iter().collect::<HashSet<_>>()),
        member_ids: member_ids.into_iter().collect(),
    })
}

fn rule_project(project: &Project) -> RuleProject {
    let mut columns: Vec<&Column> = project.columns.iter().collect();
    let mut labels: Vec<LabelRef> = project.labels.iter().map(LabelRef::from).collect();

    columns.sort_by_key(|column| (column.position, column.id));
    labels.sort_by(|a, b| (&a.name, a.id).cmp(&(&b.name, b.id)));

    RuleProject {
        id: project.id,
        name: project.name.clone(),
        columns: columns
            .into_iter()
            .map(|column| ColumnRef {
                id: column.id,
                name: column.name.clone(),
            })
            .collect(),
        labels,
    }
}
