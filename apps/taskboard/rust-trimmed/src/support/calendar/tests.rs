use laravel::time::civil::date;

use super::{end_of_week, parse_date, start_of_week};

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

#[test]
fn dates_parse_only_as_real_year_month_day() {
    assert_eq!(parse_date("2026-02-28"), Some(date(2026, 2, 28)));
    assert_eq!(parse_date("2026-02-29"), None);
    assert_eq!(parse_date("2026-2-28"), None);
    assert_eq!(parse_date("28/02/2026"), None);
    assert_eq!(parse_date("2026-02-28T00:00"), None);
}
