use laravel::time::civil::date;

use super::next_due_on;
use crate::models::Recurrence;

#[test]
fn tasks_that_dont_repeat_have_no_next_date() {
    assert_eq!(next_due_on(Recurrence::None, date(2026, 3, 10)), None);
}

#[test]
fn daily_and_weekly_tasks_move_by_a_day_or_a_week() {
    assert_eq!(
        next_due_on(Recurrence::Daily, date(2026, 12, 31)),
        Some(date(2027, 1, 1))
    );
    assert_eq!(
        next_due_on(Recurrence::Weekly, date(2026, 2, 26)),
        Some(date(2026, 3, 5))
    );
}

#[test]
fn monthly_tasks_keep_their_day_of_the_month() {
    assert_eq!(
        next_due_on(Recurrence::Monthly, date(2026, 1, 15)),
        Some(date(2026, 2, 15))
    );
    assert_eq!(
        next_due_on(Recurrence::Monthly, date(2026, 12, 5)),
        Some(date(2027, 1, 5))
    );
}

#[test]
fn missing_days_round_down_to_the_end_of_the_month() {
    assert_eq!(
        next_due_on(Recurrence::Monthly, date(2026, 3, 30)),
        Some(date(2026, 4, 30))
    );
    assert_eq!(
        next_due_on(Recurrence::Monthly, date(2026, 1, 29)),
        Some(date(2026, 2, 28))
    );
}

#[test]
fn month_ends_stay_on_the_end_of_the_month() {
    assert_eq!(
        next_due_on(Recurrence::Monthly, date(2026, 4, 30)),
        Some(date(2026, 5, 31))
    );
    assert_eq!(
        next_due_on(Recurrence::Monthly, date(2026, 1, 31)),
        Some(date(2026, 2, 28))
    );
    assert_eq!(
        next_due_on(Recurrence::Monthly, date(2028, 1, 31)),
        Some(date(2028, 2, 29))
    );
    assert_eq!(
        next_due_on(Recurrence::Monthly, date(2028, 2, 29)),
        Some(date(2028, 3, 31))
    );
}
