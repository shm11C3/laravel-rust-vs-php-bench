use std::collections::BTreeMap;

use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::support::{calendar, time_report};

/// A completed task: the day it was completed on, in UTC, and the hours it took.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Completion {
    pub completed_on: Date,
    pub hours: f64,
}

/// How many tasks were completed and how long they took, in hours. Without tasks, every
/// statistic is `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Summary {
    pub completed: usize,
    pub average_hours: Option<f64>,
    pub median_hours: Option<f64>,
    pub p90_hours: Option<f64>,
}

/// The hours from a task's creation to its completion, to one decimal.
pub fn hours(created_at: Timestamp, completed_at: Timestamp) -> f64 {
    round(completed_at.duration_since(created_at).as_secs_f64() / 3600.0)
}

/// The average, rounded to one decimal, and the median and 90th percentile by the nearest-rank
/// method, of hours already rounded to one decimal.
pub fn summarize(hours: &[f64]) -> Summary {
    if hours.is_empty() {
        return Summary::default();
    }

    let mut sorted = hours.to_vec();

    sorted.sort_by(f64::total_cmp);

    #[expect(clippy::cast_precision_loss, reason = "a report never holds 2^52 tasks")]
    let average = sorted.iter().sum::<f64>() / sorted.len() as f64;

    Summary {
        completed: sorted.len(),
        average_hours: Some(round(average)),
        median_hours: Some(nearest_rank(&sorted, 50)),
        p90_hours: Some(nearest_rank(&sorted, 90)),
    }
}

/// The value at rank ceil(percentile / 100 × n) of sorted values.
pub fn nearest_rank(sorted: &[f64], percentile: usize) -> f64 {
    let rank = (percentile * sorted.len()).div_ceil(100).max(1);

    sorted[rank - 1]
}

/// A summary for every week that overlaps the period, empty weeks included, keyed by Monday.
/// Completions outside the period are left out.
pub fn by_week(completions: &[Completion], from: Date, to: Date) -> Vec<(Date, Summary)> {
    let mut weeks: BTreeMap<Date, Vec<f64>> = time_report::weeks(from, to)
        .into_iter()
        .map(|week| (week, Vec::new()))
        .collect();

    for completion in completions {
        if (from..=to).contains(&completion.completed_on)
            && let Some(hours) = weeks.get_mut(&calendar::start_of_week(completion.completed_on))
        {
            hours.push(completion.hours);
        }
    }

    weeks
        .into_iter()
        .map(|(week, hours)| (week, summarize(&hours)))
        .collect()
}

fn round(hours: f64) -> f64 {
    (hours * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests;
