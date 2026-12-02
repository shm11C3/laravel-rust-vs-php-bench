use laravel::time::civil::date;

use super::{BurndownPoint, BurndownTask, Progress, burndown, remaining_on};

fn task(created_on: (i16, i8, i8), completed_on: Option<(i16, i8, i8)>) -> BurndownTask {
    BurndownTask {
        created_on: date(created_on.0, created_on.1, created_on.2),
        completed_on: completed_on.map(|(year, month, day)| date(year, month, day)),
    }
}

fn remaining(points: &[BurndownPoint]) -> Vec<u64> {
    points.iter().map(|point| point.remaining).collect()
}

#[test]
fn progress_without_tasks_is_zero() {
    assert_eq!(
        Progress::of(0, 0),
        Progress {
            total: 0,
            done: 0,
            percent: 0
        }
    );
}

#[test]
fn progress_rounds_to_the_nearest_percent() {
    assert_eq!(Progress::of(3, 1).percent, 33);
    assert_eq!(Progress::of(3, 2).percent, 67);
    assert_eq!(Progress::of(4, 4).percent, 100);
}

#[test]
fn progress_rounds_halves_up() {
    assert_eq!(Progress::of(8, 1).percent, 13);
    assert_eq!(Progress::of(200, 1).percent, 1);
    assert_eq!(Progress::of(400, 1).percent, 0);
}

#[test]
fn the_period_runs_from_the_start_to_the_due_date() {
    let tasks = [task((2026, 11, 30), None), task((2026, 12, 1), Some((2026, 12, 2)))];

    let points = burndown(
        Some(date(2026, 12, 1)),
        Some(date(2026, 12, 3)),
        date(2026, 12, 10),
        &tasks,
    );

    assert_eq!(
        points.iter().map(|point| point.date).collect::<Vec<_>>(),
        vec![date(2026, 12, 1), date(2026, 12, 2), date(2026, 12, 3)]
    );
    assert_eq!(remaining(&points), vec![2, 1, 1]);
}

#[test]
fn the_period_stops_at_today_before_the_due_date() {
    let points = burndown(
        Some(date(2026, 12, 1)),
        Some(date(2026, 12, 31)),
        date(2026, 12, 2),
        &[],
    );

    assert_eq!(points.len(), 2);
    assert_eq!(points[1].date, date(2026, 12, 2));
}

#[test]
fn without_a_start_date_the_period_starts_with_the_first_task() {
    let tasks = [task((2026, 12, 3), None), task((2026, 12, 1), None)];

    let points = burndown(None, None, date(2026, 12, 4), &tasks);

    assert_eq!(points[0].date, date(2026, 12, 1));
    assert_eq!(remaining(&points), vec![1, 1, 2, 2]);
}

#[test]
fn without_dates_or_tasks_the_period_is_today() {
    let points = burndown(None, None, date(2026, 12, 2), &[]);

    assert_eq!(
        points,
        vec![BurndownPoint {
            date: date(2026, 12, 2),
            remaining: 0
        }]
    );
}

#[test]
fn a_reversed_period_has_no_points() {
    assert_eq!(
        burndown(Some(date(2026, 12, 5)), Some(date(2026, 12, 1)), date(2026, 12, 9), &[]),
        vec![]
    );
    assert_eq!(burndown(Some(date(2026, 12, 5)), None, date(2026, 12, 4), &[]), vec![]);
}

#[test]
fn tasks_count_as_remaining_until_the_day_they_are_completed() {
    let tasks = [task((2026, 12, 1), Some((2026, 12, 3)))];

    assert_eq!(remaining_on(date(2026, 11, 30), &tasks), 0);
    assert_eq!(remaining_on(date(2026, 12, 1), &tasks), 1);
    assert_eq!(remaining_on(date(2026, 12, 2), &tasks), 1);
    assert_eq!(remaining_on(date(2026, 12, 3), &tasks), 0);
}

#[test]
fn a_task_created_and_completed_on_the_same_day_never_remains() {
    let tasks = [task((2026, 12, 1), Some((2026, 12, 1)))];

    assert_eq!(remaining_on(date(2026, 12, 1), &tasks), 0);
}
