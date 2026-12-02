use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use laravel::time::ToSpan;
use laravel::time::civil::Date;

use crate::support::calendar;

/// One logged stretch of work, with the labels its task carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub user_id: i64,
    pub label_ids: Vec<i64>,
    pub spent_on: Date,
    pub minutes: i64,
}

/// Minutes as hours and minutes, such as `"12h 30m"`.
pub fn format(minutes: i64) -> String {
    format!("{}h {}m", minutes / 60, minutes % 60)
}

pub fn total(entries: &[Entry]) -> i64 {
    entries.iter().map(|entry| entry.minutes).sum()
}

/// Minutes per user, most first, ties broken by user ID.
pub fn by_user(entries: &[Entry]) -> Vec<(i64, i64)> {
    let mut totals: BTreeMap<i64, i64> = BTreeMap::new();

    for entry in entries {
        *totals.entry(entry.user_id).or_default() += entry.minutes;
    }

    ranked(totals.into_iter().collect())
}

/// Minutes per label, most first. Time on a task with several labels counts toward each of them,
/// and time on unlabelled tasks is totalled under `None`, which sorts last among ties.
pub fn by_label(entries: &[Entry]) -> Vec<(Option<i64>, i64)> {
    let mut totals: BTreeMap<Option<i64>, i64> = BTreeMap::new();

    for entry in entries {
        let labels: BTreeSet<i64> = entry.label_ids.iter().copied().collect();

        if labels.is_empty() {
            *totals.entry(None).or_default() += entry.minutes;
        }

        for label_id in labels {
            *totals.entry(Some(label_id)).or_default() += entry.minutes;
        }
    }

    let mut rows: Vec<(Option<i64>, i64)> = totals.into_iter().collect();

    rows.sort_by_key(|&(id, minutes)| (Reverse(minutes), id.is_none(), id));

    rows
}

/// Minutes per week for every week the period touches, empty weeks included, keyed by Monday.
pub fn by_week(entries: &[Entry], from: Date, to: Date) -> Vec<(Date, i64)> {
    let mut weeks: BTreeMap<Date, i64> = weeks(from, to).into_iter().map(|week| (week, 0)).collect();

    for entry in entries {
        if let Some(minutes) = weeks.get_mut(&calendar::start_of_week(entry.spent_on)) {
            *minutes += entry.minutes;
        }
    }

    weeks.into_iter().collect()
}

/// The Mondays of the weeks that overlap the period, in order.
pub fn weeks(from: Date, to: Date) -> Vec<Date> {
    let mut weeks = Vec::new();
    let mut week = calendar::start_of_week(from);

    while week <= to {
        weeks.push(week);

        match week.checked_add(1.week()) {
            Ok(next) => week = next,
            Err(_) => break,
        }
    }

    weeks
}

fn ranked(mut rows: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    rows.sort_by_key(|&(id, minutes)| (Reverse(minutes), id));

    rows
}

#[cfg(test)]
mod tests;
