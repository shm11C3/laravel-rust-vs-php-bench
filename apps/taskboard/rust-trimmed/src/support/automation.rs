use std::collections::HashSet;

use serde_json::Value;

use crate::models::{ActionType, ConditionField, ConditionOperator, Priority, RuleCondition};

const MAX_COMMENT_LENGTH: usize = 1000;

/// What a rule's conditions look at on a task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskFacts {
    pub priority: Priority,
    pub label_ids: Vec<i64>,
    pub column_id: i64,
    pub assignee_id: Option<i64>,
}

/// Whether the task satisfies every condition. A rule without conditions always matches.
pub fn matches(conditions: &[RuleCondition], task: &TaskFacts) -> bool {
    conditions.iter().all(|condition| holds(condition, task))
}

/// Reads a rule value that names a record: a JSON number, or a number written as text.
pub fn id_of(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number.as_i64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

pub fn priority_of(value: &Value) -> Option<Priority> {
    serde_json::from_value(value.clone()).ok()
}

/// What a rule's values may refer to. Without a valid project, labels and columns aren't checked
/// against it, so a bad project doesn't also flag every value that names one of its records.
#[derive(Clone, Debug, Default)]
pub struct RuleTargets {
    pub label_ids: Option<HashSet<i64>>,
    pub column_ids: Option<HashSet<i64>>,
    pub member_ids: HashSet<i64>,
}

/// The value a condition compares with, normalized, or why it can't be used. Conditions that
/// only check whether a field is set store no value.
pub fn condition_value(
    field: ConditionField,
    operator: ConditionOperator,
    value: &Value,
    targets: &RuleTargets,
) -> Result<Value, &'static str> {
    if matches!(operator, ConditionOperator::IsSet | ConditionOperator::IsNotSet) {
        return Ok(Value::Null);
    }

    match field {
        ConditionField::Priority => priority_value(value),
        ConditionField::Label => record_value(value, targets.label_ids.as_ref(), LABEL_ERROR),
        ConditionField::Column => record_value(value, targets.column_ids.as_ref(), COLUMN_ERROR),
        ConditionField::Assignee => member_value(value, targets),
    }
}

/// The value an action sets, normalized, or why it can't be used.
pub fn action_value(kind: ActionType, value: &Value, targets: &RuleTargets) -> Result<Value, &'static str> {
    match kind {
        ActionType::SetAssignee => member_value(value, targets),
        ActionType::AddLabel => record_value(value, targets.label_ids.as_ref(), LABEL_ERROR),
        ActionType::SetPriority => priority_value(value),
        ActionType::MoveToColumn => record_value(value, targets.column_ids.as_ref(), COLUMN_ERROR),
        ActionType::PostComment => match value.as_str().map(str::trim) {
            Some(body) if !body.is_empty() && body.chars().count() <= MAX_COMMENT_LENGTH => Ok(Value::from(body)),
            _ => Err("Write a comment of 1 to 1000 characters."),
        },
    }
}

const LABEL_ERROR: &str = "Choose one of the project's labels.";
const COLUMN_ERROR: &str = "Choose one of the project's columns.";

fn priority_value(value: &Value) -> Result<Value, &'static str> {
    priority_of(value)
        .map(|priority| serde_json::to_value(priority).unwrap_or_default())
        .ok_or("Choose a valid priority.")
}

fn record_value(value: &Value, known: Option<&HashSet<i64>>, error: &'static str) -> Result<Value, &'static str> {
    match id_of(value) {
        Some(id) if known.is_none_or(|known| known.contains(&id)) => Ok(Value::from(id)),
        _ => Err(error),
    }
}

/// `null` stands for nobody.
fn member_value(value: &Value, targets: &RuleTargets) -> Result<Value, &'static str> {
    if value.is_null() {
        return Ok(Value::Null);
    }

    match id_of(value) {
        Some(id) if targets.member_ids.contains(&id) => Ok(Value::from(id)),
        _ => Err("Choose a member of the organization."),
    }
}

fn holds(condition: &RuleCondition, task: &TaskFacts) -> bool {
    match condition.operator {
        ConditionOperator::Is => equals(condition.field, &condition.value, task),
        ConditionOperator::IsNot => !equals(condition.field, &condition.value, task),
        ConditionOperator::IsSet => present(condition.field, task),
        ConditionOperator::IsNotSet => !present(condition.field, task),
    }
}

/// A label condition asks whether the task carries the label; an assignee of `null` means nobody.
fn equals(field: ConditionField, value: &Value, task: &TaskFacts) -> bool {
    match field {
        ConditionField::Priority => priority_of(value) == Some(task.priority),
        ConditionField::Label => id_of(value).is_some_and(|id| task.label_ids.contains(&id)),
        ConditionField::Column => id_of(value) == Some(task.column_id),
        ConditionField::Assignee => id_of(value) == task.assignee_id,
    }
}

/// A priority is set unless it's `none`, and every task sits in some column.
fn present(field: ConditionField, task: &TaskFacts) -> bool {
    match field {
        ConditionField::Priority => task.priority != Priority::None,
        ConditionField::Label => !task.label_ids.is_empty(),
        ConditionField::Column => true,
        ConditionField::Assignee => task.assignee_id.is_some(),
    }
}

#[cfg(test)]
mod tests;
