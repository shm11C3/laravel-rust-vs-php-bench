use laravel::time::civil::date;

use super::{end_of_week, start_of_week};

#[test]
fn weeks_start_on_monday() {
    assert_eq!(start_of_week(date(2026, 12, 2)), date(2026, 11, 30));
    assert_eq!(start_of_week(date(2026, 11, 30)), date(2026, 11, 30));
    assert_eq!(start_of_week(date(2026, 12, 6)), date(2026, 11, 30));
}

#[test]
fn weeks_end_on_sunday() {
    assert_eq!(end_of_week(date(2026, 12, 2)), date(2026, 12, 6));
    assert_eq!(end_of_week(date(2026, 12, 6)), date(2026, 12, 6));
    assert_eq!(end_of_week(date(2026, 12, 28)), date(2027, 1, 3));
}
