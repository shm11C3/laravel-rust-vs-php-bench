use laravel::time::ToSpan;
use laravel::time::civil::Date;
use serde::Serialize;

/// How far along a milestone is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub total: u64,
    pub done: u64,
    pub percent: u64,
}

impl Progress {
    /// The percentage is rounded half up, and 0 when there are no tasks.
    pub fn of(total: u64, done: u64) -> Self {
        let percent = if total == 0 {
            0
        } else {
            (done * 200 + total) / (total * 2)
        };

        Self { total, done, percent }
    }
}

/// A milestone task's life in the viewer's calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BurndownTask {
    pub created_on: Date,
    pub completed_on: Option<Date>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct BurndownPoint {
    pub date: Date,
    pub remaining: u64,
}

/// The open-task count at the end of each day of the milestone. The period runs from the start
/// date (or the day the first task was created, or today) to the due date or today, whichever
/// comes first. A reversed period has no points.
pub fn burndown(
    starts_on: Option<Date>,
    due_on: Option<Date>,
    today: Date,
    tasks: &[BurndownTask],
) -> Vec<BurndownPoint> {
    let first_created_on = tasks.iter().map(|task| task.created_on).min();
    let from = starts_on.or(first_created_on).unwrap_or(today);
    let to = due_on.map_or(today, |due_on| due_on.min(today));

    let mut points = Vec::new();
    let mut day = from;

    while day <= to {
        points.push(BurndownPoint {
            date: day,
            remaining: remaining_on(day, tasks),
        });

        let Ok(next) = day.checked_add(1.day()) else {
            break;
        };

        day = next;
    }

    points
}

/// Tasks created by the end of `date` that weren't completed by then.
pub fn remaining_on(date: Date, tasks: &[BurndownTask]) -> u64 {
    let open = tasks
        .iter()
        .filter(|task| task.created_on <= date && task.completed_on.is_none_or(|completed_on| completed_on > date))
        .count();

    u64::try_from(open).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests;
