use laravel::time::civil::{Date, date};

use super::{Entry, by_label, by_user, by_week, format, total, weeks};

fn entry(user_id: i64, label_ids: &[i64], spent_on: Date, minutes: i64) -> Entry {
    Entry {
        user_id,
        label_ids: label_ids.to_vec(),
        spent_on,
        minutes,
    }
}

fn entries() -> Vec<Entry> {
    vec![
        entry(2, &[10, 20], date(2026, 12, 2), 90),
        entry(1, &[10], date(2026, 11, 30), 60),
        entry(1, &[], date(2026, 12, 8), 30),
        entry(3, &[20], date(2026, 12, 9), 30),
    ]
}

#[test]
fn minutes_are_written_as_hours_and_minutes() {
    assert_eq!(format(0), "0h 0m");
    assert_eq!(format(45), "0h 45m");
    assert_eq!(format(750), "12h 30m");
    assert_eq!(format(1500), "25h 0m");
}

#[test]
fn the_total_adds_every_entry() {
    assert_eq!(total(&entries()), 210);
    assert_eq!(total(&[]), 0);
}

#[test]
fn users_are_ranked_by_minutes_then_id() {
    assert_eq!(by_user(&entries()), [(1, 90), (2, 90), (3, 30)]);
}

#[test]
fn time_counts_toward_every_label_and_unlabelled_time_comes_last_among_ties() {
    assert_eq!(by_label(&entries()), [(Some(10), 150), (Some(20), 120), (None, 30)]);

    let tied = [
        entry(1, &[], date(2026, 12, 1), 30),
        entry(1, &[5], date(2026, 12, 1), 30),
    ];

    assert_eq!(by_label(&tied), [(Some(5), 30), (None, 30)]);
}

#[test]
fn a_label_listed_twice_counts_once() {
    assert_eq!(by_label(&[entry(1, &[4, 4], date(2026, 12, 1), 15)]), [(Some(4), 15)]);
}

#[test]
fn weeks_start_on_monday_and_cover_the_whole_period() {
    assert_eq!(
        weeks(date(2026, 12, 2), date(2026, 12, 14)),
        [date(2026, 11, 30), date(2026, 12, 7), date(2026, 12, 14)]
    );
    assert_eq!(weeks(date(2026, 12, 6), date(2026, 12, 6)), [date(2026, 11, 30)]);
}

#[test]
fn every_week_is_listed_even_without_time() {
    assert_eq!(
        by_week(&entries(), date(2026, 11, 23), date(2026, 12, 13)),
        [
            (date(2026, 11, 23), 0),
            (date(2026, 11, 30), 150),
            (date(2026, 12, 7), 60),
        ]
    );
}
