use serde_json::{Value, json};

use super::value;
use crate::models::CustomFieldKind;

fn check(kind: CustomFieldKind, input: &Value) -> Result<Option<String>, &'static str> {
    value(kind, &[], false, input)
}

#[test]
fn null_and_empty_text_clear_the_value() {
    for kind in [
        CustomFieldKind::Text,
        CustomFieldKind::Number,
        CustomFieldKind::Date,
        CustomFieldKind::Select,
    ] {
        assert_eq!(check(kind, &Value::Null), Ok(None));
        assert_eq!(check(kind, &json!("")), Ok(None));
    }
}

#[test]
fn required_fields_cannot_be_cleared() {
    let required = |input: &Value| value(CustomFieldKind::Text, &[], true, input);

    assert_eq!(required(&Value::Null), Err("This field is required."));
    assert_eq!(required(&json!("")), Err("This field is required."));
    assert_eq!(required(&json!("Kept")), Ok(Some("Kept".to_owned())));
}

#[test]
fn text_is_kept_as_sent_up_to_five_hundred_characters() {
    assert_eq!(
        check(CustomFieldKind::Text, &json!("  Spaced  ")),
        Ok(Some("  Spaced  ".to_owned()))
    );
    assert_eq!(
        check(CustomFieldKind::Text, &json!("é".repeat(500))),
        Ok(Some("é".repeat(500)))
    );
    assert!(check(CustomFieldKind::Text, &json!("a".repeat(501))).is_err());
    assert!(check(CustomFieldKind::Text, &json!(12)).is_err());
    assert!(check(CustomFieldKind::Text, &json!(["a"])).is_err());
}

#[test]
fn numbers_are_stored_in_their_shortest_form() {
    assert_eq!(check(CustomFieldKind::Number, &json!(12)), Ok(Some("12".to_owned())));
    assert_eq!(check(CustomFieldKind::Number, &json!(-3)), Ok(Some("-3".to_owned())));
    assert_eq!(
        check(CustomFieldKind::Number, &json!(12.5)),
        Ok(Some("12.5".to_owned()))
    );
    assert_eq!(check(CustomFieldKind::Number, &json!(2.0)), Ok(Some("2".to_owned())));
}

#[test]
fn decimals_sent_as_text_are_stored_unchanged() {
    assert_eq!(
        check(CustomFieldKind::Number, &json!("3.50")),
        Ok(Some("3.50".to_owned()))
    );
    assert_eq!(check(CustomFieldKind::Number, &json!("-7")), Ok(Some("-7".to_owned())));
    assert_eq!(
        check(CustomFieldKind::Number, &json!("007")),
        Ok(Some("007".to_owned()))
    );
}

#[test]
fn other_values_are_not_numbers() {
    for input in [
        json!("1."),
        json!(".5"),
        json!("1e3"),
        json!("+1"),
        json!("-"),
        json!("ten"),
        json!(true),
        json!([1]),
    ] {
        assert_eq!(
            check(CustomFieldKind::Number, &input),
            Err("The value must be a number.")
        );
    }
}

#[test]
fn dates_must_be_real_and_written_year_month_day() {
    assert_eq!(
        check(CustomFieldKind::Date, &json!("2026-12-31")),
        Ok(Some("2026-12-31".to_owned()))
    );
    assert!(check(CustomFieldKind::Date, &json!("2026-02-30")).is_err());
    assert!(check(CustomFieldKind::Date, &json!("31/12/2026")).is_err());
    assert!(check(CustomFieldKind::Date, &json!(20_261_231)).is_err());
}

#[test]
fn selections_must_match_an_option_exactly() {
    let options = ["Small".to_owned(), "Large".to_owned()];
    let select = |input: &Value| value(CustomFieldKind::Select, &options, false, input);

    assert_eq!(select(&json!("Large")), Ok(Some("Large".to_owned())));
    assert_eq!(
        select(&json!("large")),
        Err("The value must be one of the field's options.")
    );
    assert!(select(&json!("Medium")).is_err());
    assert!(select(&json!(1)).is_err());
}
