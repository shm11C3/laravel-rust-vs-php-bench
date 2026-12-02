use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Organization, Project};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    TaskCreated,
    TaskMoved,
    TaskCompleted,
    DueSoon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ConditionField {
    Priority,
    Label,
    Column,
    Assignee,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ConditionOperator {
    Is,
    IsNot,
    IsSet,
    IsNotSet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ActionType {
    SetAssignee,
    AddLabel,
    SetPriority,
    MoveToColumn,
    PostComment,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleCondition {
    pub field: ConditionField,
    pub operator: ConditionOperator,
    #[serde(default)]
    pub value: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleAction {
    #[serde(rename = "type")]
    pub kind: ActionType,
    #[serde(default)]
    pub value: serde_json::Value,
}

#[model]
pub struct AutomationRule {
    pub id: i64,
    pub organization_id: i64,
    pub project_id: i64,
    pub name: String,
    pub trigger: Trigger,
    #[default]
    pub conditions: Json<Vec<RuleCondition>>,
    pub actions: Json<Vec<RuleAction>>,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub project: BelongsTo<Project>,
}

#[factory(AutomationRule)]
pub struct AutomationRuleFactory;

impl AutomationRuleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AutomationRule> {
        let actions = Json(vec![RuleAction {
            kind: ActionType::SetPriority,
            value: "high".into(),
        }]);

        create!(AutomationRule {
            organization: Organization::factory(),
            project: Project::factory(),
            name: fake.words(3),
            trigger: Trigger::TaskCreated,
            actions,
        })
    }
}
