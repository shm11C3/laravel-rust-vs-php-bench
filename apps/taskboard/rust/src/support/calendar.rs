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

#[cfg(test)]
mod tests;
