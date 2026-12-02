use std::collections::HashMap;

use laravel::time::civil::{Date, date};

use super::{Counts, Member, OpenTask, rows, unassigned};

fn member(id: i64, name: &str, today: Date) -> Member {
    Member {
        id,
        name: name.to_owned(),
        today,
    }
}

fn task(assignee_id: Option<i64>, project_id: i64, due_on: Option<Date>, estimate_minutes: Option<i32>) -> OpenTask {
    OpenTask {
        assignee_id,
        project_id,
        due_on,
        estimate_minutes,
    }
}

fn names() -> HashMap<i64, String> {
    HashMap::from([(1, "Website".to_owned()), (2, "App".to_owned()), (3, "App".to_owned())])
}

#[test]
fn members_are_ordered_by_open_tasks_then_name() {
    let today = date(2026, 12, 2);
    let members = [
        member(10, "Zoe", today),
        member(11, "Ada", today),
        member(12, "Bob", today),
    ];
    let tasks = [task(Some(10), 1, None, None), task(Some(12), 1, None, None)];

    let order: Vec<i64> = rows(&members, &tasks, &names()).iter().map(|row| row.user_id).collect();

    assert_eq!(order, vec![12, 10, 11]);
}

#[test]
fn members_without_tasks_still_get_a_row() {
    let today = date(2026, 12, 2);

    let rows = rows(&[member(10, "Ada", today)], &[], &names());

    assert_eq!(rows[0].counts, Counts::default());
    assert_eq!(rows[0].estimate_minutes, 0);
    assert_eq!(rows[0].projects, Vec::new());
}

#[test]
fn overdue_uses_each_members_own_today() {
    let tasks = [
        task(Some(10), 1, Some(date(2026, 12, 1)), None),
        task(Some(11), 1, Some(date(2026, 12, 1)), None),
    ];
    let members = [
        member(10, "Ada", date(2026, 12, 2)),
        member(11, "Bob", date(2026, 12, 1)),
    ];

    let rows = rows(&members, &tasks, &names());

    assert_eq!(
        rows[0].counts,
        Counts {
            open_tasks: 1,
            overdue_tasks: 1
        }
    );
    assert_eq!(
        rows[1].counts,
        Counts {
            open_tasks: 1,
            overdue_tasks: 0
        }
    );
}

#[test]
fn estimates_add_up_with_missing_ones_as_zero() {
    let today = date(2026, 12, 2);
    let tasks = [
        task(Some(10), 1, None, Some(90)),
        task(Some(10), 1, None, None),
        task(Some(10), 2, None, Some(30)),
    ];

    let rows = rows(&[member(10, "Ada", today)], &tasks, &names());

    assert_eq!(rows[0].estimate_minutes, 120);
}

#[test]
fn projects_are_counted_and_ordered_by_name_then_id() {
    let today = date(2026, 12, 2);
    let tasks = [
        task(Some(10), 1, None, None),
        task(Some(10), 3, None, None),
        task(Some(10), 1, None, None),
        task(Some(10), 2, None, None),
    ];

    let rows = rows(&[member(10, "Ada", today)], &tasks, &names());

    assert_eq!(rows[0].projects, vec![(2, 1), (3, 1), (1, 2)]);
}

#[test]
fn unassigned_tasks_are_counted_against_the_given_day() {
    let tasks = [
        task(None, 1, Some(date(2026, 12, 1)), None),
        task(None, 1, Some(date(2026, 12, 2)), None),
        task(None, 1, None, None),
        task(Some(10), 1, Some(date(2026, 11, 1)), None),
    ];

    assert_eq!(
        unassigned(&tasks, date(2026, 12, 2)),
        Counts {
            open_tasks: 3,
            overdue_tasks: 1
        }
    );
}
