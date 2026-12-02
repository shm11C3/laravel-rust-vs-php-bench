use serde_json::Value;

use crate::models::CustomFieldKind;
use crate::support::calendar;

/// The longest text a text field holds, in characters.
pub const TEXT_MAX: usize = 500;

/// What a task's value for a field becomes: `Ok(None)` clears it, and `Ok(Some(text))` stores
/// `text`. An empty string clears the value too. Otherwise, the value must fit the field's kind:
/// text up to 500 characters, a number (a JSON number, or a decimal written as text), a
/// `YYYY-MM-DD` date, or one of a select field's `options`.
pub fn value(
    kind: CustomFieldKind,
    options: &[String],
    required: bool,
    input: &Value,
) -> Result<Option<String>, &'static str> {
    if input.is_null() || input.as_str() == Some("") {
        return if required {
            Err("This field is required.")
        } else {
            Ok(None)
        };
    }

    let text = input.as_str();

    let stored = match kind {
        CustomFieldKind::Text => text
            .filter(|text| text.chars().count() <= TEXT_MAX)
            .map(str::to_owned)
            .ok_or("The value must be text of at most 500 characters.")?,
        CustomFieldKind::Number => number(input).ok_or("The value must be a number.")?,
        CustomFieldKind::Date => text
            .filter(|text| calendar::parse_date(text).is_some())
            .map(str::to_owned)
            .ok_or("The value must be a date in YYYY-MM-DD format.")?,
        CustomFieldKind::Select => text
            .filter(|text| options.iter().any(|option| option == text))
            .map(str::to_owned)
            .ok_or("The value must be one of the field's options.")?,
    };

    Ok(Some(stored))
}

/// A number as it's stored: integers as written, other JSON numbers in their shortest form (so
/// `2.0` is `"2"`), and decimals sent as text unchanged.
fn number(input: &Value) -> Option<String> {
    match input {
        Value::Number(number) => match number.as_f64() {
            Some(float) if number.is_f64() => float.is_finite().then(|| float.to_string()),
            _ => Some(number.to_string()),
        },
        Value::String(text) if is_decimal(text) => Some(text.clone()),
        _ => None,
    }
}

/// Digits with an optional minus sign and fraction, as in `-12.50`.
fn is_decimal(text: &str) -> bool {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (unsigned, None),
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());

    digits(whole) && fraction.is_none_or(digits)
}

#[cfg(test)]
mod tests;
