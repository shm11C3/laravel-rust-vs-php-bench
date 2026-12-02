use serde_json::json;

use super::Changes;
use crate::models::Priority;

#[test]
fn only_changed_fields_are_recorded() -> serde_json::Result<()> {
    let mut changes = Changes::default();

    changes.record("title", &"Old", &"New")?;
    changes.record("priority", &Priority::Low, &Priority::Low)?;
    changes.record("estimate_minutes", &None, &Some(30))?;

    assert_eq!(
        serde_json::to_value(&changes)?,
        json!({ "title": ["Old", "New"], "estimate_minutes": [null, 30] })
    );

    Ok(())
}

#[test]
fn enums_are_recorded_as_lowercase_strings() -> serde_json::Result<()> {
    let mut changes = Changes::default();

    changes.record("priority", &Priority::None, &Priority::Urgent)?;

    assert_eq!(changes.get("priority"), Some(&json!(["none", "urgent"])));

    Ok(())
}

#[test]
fn an_update_without_differences_has_no_changes() -> serde_json::Result<()> {
    let mut changes = Changes::default();

    changes.record("title", &"Same", &"Same")?;

    assert!(changes.is_empty());

    Ok(())
}

#[test]
fn notes_add_context_without_replacing_a_change() -> serde_json::Result<()> {
    let mut changes = Changes::default();

    changes.record("url", &"https://old.test", &"https://new.test")?;
    changes.note("url", &"https://new.test")?;
    changes.note("name", &"Deploys")?;

    assert_eq!(
        serde_json::to_value(&changes)?,
        json!({ "url": ["https://old.test", "https://new.test"], "name": "Deploys" })
    );

    Ok(())
}

#[test]
fn changes_nest_under_a_field() -> serde_json::Result<()> {
    let mut values = Changes::default();
    let mut changes = Changes::default();

    values.record("Size", &None, &Some("Large"))?;
    changes.note("custom_fields", &values)?;

    assert_eq!(
        serde_json::to_value(&changes)?,
        json!({ "custom_fields": { "Size": [null, "Large"] } })
    );

    Ok(())
}
