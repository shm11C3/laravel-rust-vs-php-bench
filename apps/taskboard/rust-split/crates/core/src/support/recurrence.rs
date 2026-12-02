use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::models::Recurrence;

/// The due date of the next occurrence after `from`. Monthly tasks keep their day of the month,
/// falling back to the month's last day, and a task due on a month's last day stays on the last
/// day of each month.
pub fn next_due_on(recurrence: Recurrence, from: Date) -> Option<Date> {
    match recurrence {
        Recurrence::None => None,
        Recurrence::Daily => from.checked_add(1.day()).ok(),
        Recurrence::Weekly => from.checked_add(1.week()).ok(),
        Recurrence::Monthly if from == from.last_of_month() => from
            .first_of_month()
            .checked_add(1.month())
            .ok()
            .map(Date::last_of_month),
        Recurrence::Monthly => from.checked_add(1.month()).ok(),
    }
}

#[cfg(test)]
mod tests;
