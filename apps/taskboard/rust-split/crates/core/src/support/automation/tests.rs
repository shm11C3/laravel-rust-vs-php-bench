use std::collections::HashSet;

use serde_json::{Value, json};

use super::{RuleTargets, TaskFacts, action_value, condition_value, id_of, matches};
use crate::models::{ActionType, ConditionField, ConditionOperator, Priority, RuleCondition};

fn task() -> TaskFacts {
    TaskFacts {
        priority: Priority::High,
        label_ids: vec![3, 7],
        column_id: 10,
        assignee_id: Some(42),
    }
}

fn condition(field: ConditionField, operator: ConditionOperator, value: Value) -> RuleCondition {
    RuleCondition { field, operator, value }
}

fn holds(field: ConditionField, operator: ConditionOperator, value: Value, task: &TaskFacts) -> bool {
    matches(&[condition(field, operator, value)], task)
}

#[test]
fn rules_without_conditions_always_match() {
    assert!(matches(&[], &task()));
}

#[test]
fn every_condition_must_hold() {
    let conditions = [
        condition(ConditionField::Priority, ConditionOperator::Is, json!("high")),
        condition(ConditionField::Column, ConditionOperator::Is, json!(11)),
    ];

    assert!(!matches(&conditions, &task()));
    assert!(matches(&conditions[..1], &task()));
}

#[test]
fn priorities_compare_by_value() {
    use ConditionOperator::{Is, IsNot};

    assert!(holds(ConditionField::Priority, Is, json!("high"), &task()));
    assert!(!holds(ConditionField::Priority, Is, json!("low"), &task()));
    assert!(holds(ConditionField::Priority, IsNot, json!("low"), &task()));
    assert!(!holds(ConditionField::Priority, Is, json!("bogus"), &task()));
}

#[test]
fn labels_match_when_the_task_carries_them() {
    use ConditionOperator::{Is, IsNot};

    assert!(holds(ConditionField::Label, Is, json!(7), &task()));
    assert!(holds(ConditionField::Label, Is, json!("3"), &task()));
    assert!(!holds(ConditionField::Label, Is, json!(4), &task()));
    assert!(holds(ConditionField::Label, IsNot, json!(4), &task()));
}

#[test]
fn columns_compare_by_id() {
    assert!(holds(ConditionField::Column, ConditionOperator::Is, json!(10), &task()));
    assert!(holds(
        ConditionField::Column,
        ConditionOperator::IsNot,
        json!(11),
        &task()
    ));
}

#[test]
fn assignees_compare_by_id_and_null_means_nobody() {
    use ConditionOperator::{Is, IsNot};

    let unassigned = TaskFacts {
        assignee_id: None,
        ..task()
    };

    assert!(holds(ConditionField::Assignee, Is, json!(42), &task()));
    assert!(!holds(ConditionField::Assignee, Is, json!(43), &task()));
    assert!(holds(ConditionField::Assignee, Is, Value::Null, &unassigned));
    assert!(holds(ConditionField::Assignee, IsNot, Value::Null, &task()));
}

#[test]
fn set_conditions_check_for_presence() {
    use ConditionOperator::{IsNotSet, IsSet};

    let bare = TaskFacts {
        priority: Priority::None,
        label_ids: vec![],
        column_id: 10,
        assignee_id: None,
    };

    for field in [
        ConditionField::Priority,
        ConditionField::Label,
        ConditionField::Assignee,
    ] {
        assert!(holds(field, IsSet, Value::Null, &task()), "{field:?}");
        assert!(holds(field, IsNotSet, Value::Null, &bare), "{field:?}");
    }

    assert!(holds(ConditionField::Column, IsSet, Value::Null, &bare));
    assert!(!holds(ConditionField::Column, IsNotSet, Value::Null, &bare));
}

#[test]
fn ids_are_read_from_numbers_and_numeric_text() {
    assert_eq!(id_of(&json!(5)), Some(5));
    assert_eq!(id_of(&json!(" 12 ")), Some(12));
    assert_eq!(id_of(&json!("x")), None);
    assert_eq!(id_of(&json!(1.5)), None);
    assert_eq!(id_of(&Value::Null), None);
}

fn targets() -> RuleTargets {
    RuleTargets {
        label_ids: Some(HashSet::from([3, 7])),
        column_ids: Some(HashSet::from([10, 11])),
        member_ids: HashSet::from([42]),
    }
}

#[test]
fn condition_values_must_fit_their_field() {
    use ConditionField::{Assignee, Column, Label, Priority};
    use ConditionOperator::Is;

    assert_eq!(
        condition_value(Priority, Is, &json!("urgent"), &targets()),
        Ok(json!("urgent"))
    );
    assert!(condition_value(Priority, Is, &json!("asap"), &targets()).is_err());
    assert_eq!(condition_value(Label, Is, &json!("7"), &targets()), Ok(json!(7)));
    assert!(condition_value(Label, Is, &json!(8), &targets()).is_err());
    assert!(condition_value(Label, Is, &Value::Null, &targets()).is_err());
    assert_eq!(condition_value(Column, Is, &json!(11), &targets()), Ok(json!(11)));
    assert!(condition_value(Column, Is, &json!(3), &targets()).is_err());
    assert_eq!(condition_value(Assignee, Is, &Value::Null, &targets()), Ok(Value::Null));
    assert_eq!(condition_value(Assignee, Is, &json!(42), &targets()), Ok(json!(42)));
    assert!(condition_value(Assignee, Is, &json!(43), &targets()).is_err());
}

#[test]
fn set_conditions_store_no_value() {
    for operator in [ConditionOperator::IsSet, ConditionOperator::IsNotSet] {
        assert_eq!(
            condition_value(ConditionField::Label, operator, &json!(999), &targets()),
            Ok(Value::Null)
        );
    }
}

#[test]
fn records_go_unchecked_without_a_project() {
    let unknown = RuleTargets {
        label_ids: None,
        column_ids: None,
        ..targets()
    };

    assert_eq!(
        action_value(ActionType::AddLabel, &json!(999), &unknown),
        Ok(json!(999))
    );
    assert!(action_value(ActionType::MoveToColumn, &json!("x"), &unknown).is_err());
}

#[test]
fn action_values_must_fit_their_type() {
    use ActionType::{AddLabel, MoveToColumn, PostComment, SetAssignee, SetPriority};

    assert_eq!(action_value(SetAssignee, &Value::Null, &targets()), Ok(Value::Null));
    assert!(action_value(SetAssignee, &json!(1), &targets()).is_err());
    assert_eq!(action_value(AddLabel, &json!(3), &targets()), Ok(json!(3)));
    assert_eq!(action_value(SetPriority, &json!("low"), &targets()), Ok(json!("low")));
    assert!(action_value(SetPriority, &Value::Null, &targets()).is_err());
    assert_eq!(action_value(MoveToColumn, &json!(10), &targets()), Ok(json!(10)));
    assert_eq!(
        action_value(PostComment, &json!(" Done "), &targets()),
        Ok(json!("Done"))
    );
    assert!(action_value(PostComment, &json!(""), &targets()).is_err());
    assert!(action_value(PostComment, &json!("x".repeat(1001)), &targets()).is_err());
    assert!(action_value(PostComment, &json!(5), &targets()).is_err());
}
