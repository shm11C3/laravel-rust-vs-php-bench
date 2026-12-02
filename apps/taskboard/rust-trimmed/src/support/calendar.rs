use laravel::time::civil::Date;
use laravel::time::{ToSpan, Weekday};

/// The Monday that starts `date`'s week.
pub fn start_of_week(date: Date) -> Date {
    let offset = date.weekday().to_monday_zero_offset();

    date.checked_sub(i64::from(offset).days()).unwrap_or(date)
}

/// The Sunday that ends `date`'s week.
pub fn end_of_week(date: Date) -> Date {
    let offset = Weekday::Sunday.to_monday_zero_offset() - date.weekday().to_monday_zero_offset();

    date.checked_add(i64::from(offset).days()).unwrap_or(date)
}

/// A real calendar date written exactly as `YYYY-MM-DD`.
pub fn parse_date(value: &str) -> Option<Date> {
    let bytes = value.as_bytes();
    let shaped = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit());

    if !shaped {
        return None;
    }

    Date::new(
        value[0..4].parse().ok()?,
        value[5..7].parse().ok()?,
        value[8..10].parse().ok()?,
    )
    .ok()
}

#[cfg(test)]
mod tests;
