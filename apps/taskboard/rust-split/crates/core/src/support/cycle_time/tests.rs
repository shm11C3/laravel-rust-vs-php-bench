use laravel::time::civil::date;
use laravel::time::{Timestamp, ToSpan};

use super::{Completion, Summary, by_week, hours, nearest_rank, summarize};

fn at(hours_later: i64, minutes: i64) -> Timestamp {
    let start: Timestamp = "2026-12-01T09:00:00Z".parse().unwrap();

    start + hours_later.hours() + minutes.minutes()
}

#[test]
fn hours_are_rounded_to_one_decimal() {
    let created = at(0, 0);

    assert!((hours(created, at(2, 0)) - 2.0).abs() < f64::EPSILON);
    assert!((hours(created, at(1, 21)) - 1.4).abs() < f64::EPSILON);
    assert!((hours(created, at(1, 26)) - 1.4).abs() < f64::EPSILON);
    assert!((hours(created, at(1, 30)) - 1.5).abs() < f64::EPSILON);
    assert!((hours(created, at(26, 6)) - 26.1).abs() < f64::EPSILON);
}

#[test]
fn nothing_completed_has_no_statistics() {
    assert_eq!(
        summarize(&[]),
        Summary {
            completed: 0,
            average_hours: None,
            median_hours: None,
            p90_hours: None
        }
    );
}

#[test]
fn statistics_come_from_the_sorted_hours() {
    assert_eq!(
        summarize(&[10.0, 1.0, 4.0, 2.5]),
        Summary {
            completed: 4,
            average_hours: Some(4.4),
            median_hours: Some(2.5),
            p90_hours: Some(10.0)
        }
    );
}

#[test]
fn the_average_is_rounded_to_one_decimal() {
    assert_eq!(summarize(&[1.0, 1.0, 1.1]).average_hours, Some(1.0));
    assert_eq!(summarize(&[0.1, 0.2]).average_hours, Some(0.2));
}

#[test]
fn ranks_round_up_and_never_fall_below_the_first() {
    let ten: Vec<f64> = (1..=10).map(f64::from).collect();

    assert!((nearest_rank(&ten, 50) - 5.0).abs() < f64::EPSILON);
    assert!((nearest_rank(&ten, 90) - 9.0).abs() < f64::EPSILON);
    assert!((nearest_rank(&ten[..9], 90) - 9.0).abs() < f64::EPSILON);
    assert!((nearest_rank(&ten[..3], 50) - 2.0).abs() < f64::EPSILON);
    assert!((nearest_rank(&[7.0], 0) - 7.0).abs() < f64::EPSILON);
}

#[test]
fn every_week_of_the_period_is_listed_from_its_monday() {
    let completions = [
        Completion {
            completed_on: date(2026, 11, 30),
            hours: 3.0,
        },
        Completion {
            completed_on: date(2026, 12, 6),
            hours: 5.0,
        },
        Completion {
            completed_on: date(2026, 12, 16),
            hours: 1.0,
        },
    ];

    let weeks = by_week(&completions, date(2026, 12, 2), date(2026, 12, 16));

    assert_eq!(
        weeks
            .iter()
            .map(|(week, summary)| (*week, summary.completed))
            .collect::<Vec<_>>(),
        vec![(date(2026, 11, 30), 1), (date(2026, 12, 7), 0), (date(2026, 12, 14), 1)]
    );
    assert_eq!(weeks[0].1.median_hours, Some(5.0));
    assert_eq!(weeks[1].1.average_hours, None);
}
