use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::hash::BuildHasher;

use laravel::time::civil::Date;
use serde::Serialize;

/// A member the report covers, with today's date where they live.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: i64,
    pub name: String,
    pub today: Date,
}

/// An open task in an active project.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenTask {
    pub assignee_id: Option<i64>,
    pub project_id: i64,
    pub due_on: Option<Date>,
    pub estimate_minutes: Option<i32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub open_tasks: usize,
    pub overdue_tasks: usize,
}

/// One member's load: their open tasks, those overdue in their timezone, the minutes estimated
/// for them, and the open tasks in each project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub user_id: i64,
    pub counts: Counts,
    pub estimate_minutes: i64,
    pub projects: Vec<(i64, usize)>,
}

/// A row for every member, busiest first, then by name and ID. A row's projects are those with
/// open tasks for the member, by project name, then ID.
pub fn rows<S: BuildHasher>(
    members: &[Member],
    tasks: &[OpenTask],
    project_names: &HashMap<i64, String, S>,
) -> Vec<Row> {
    let mut rows: Vec<(&Member, Row)> = members
        .iter()
        .map(|member| {
            let assigned: Vec<&OpenTask> = tasks
                .iter()
                .filter(|task| task.assignee_id == Some(member.id))
                .collect();

            let mut per_project: BTreeMap<i64, usize> = BTreeMap::new();

            for task in &assigned {
                *per_project.entry(task.project_id).or_default() += 1;
            }

            let mut projects: Vec<(i64, usize)> = per_project.into_iter().collect();

            projects.sort_by_key(|&(id, _)| (project_names.get(&id), id));

            let row = Row {
                user_id: member.id,
                counts: counts(assigned.iter().copied(), member.today),
                estimate_minutes: assigned
                    .iter()
                    .map(|task| i64::from(task.estimate_minutes.unwrap_or(0)))
                    .sum(),
                projects,
            };

            (member, row)
        })
        .collect();

    rows.sort_by(|(a, a_row), (b, b_row)| {
        (Reverse(a_row.counts.open_tasks), &a.name, a.id).cmp(&(Reverse(b_row.counts.open_tasks), &b.name, b.id))
    });

    rows.into_iter().map(|(_, row)| row).collect()
}

/// The open tasks nobody is assigned, with those overdue as of `today`.
pub fn unassigned(tasks: &[OpenTask], today: Date) -> Counts {
    counts(tasks.iter().filter(|task| task.assignee_id.is_none()), today)
}

fn counts<'a>(tasks: impl Iterator<Item = &'a OpenTask>, today: Date) -> Counts {
    tasks.fold(Counts::default(), |counts, task| Counts {
        open_tasks: counts.open_tasks + 1,
        overdue_tasks: counts.overdue_tasks + usize::from(task.due_on.is_some_and(|due_on| due_on < today)),
    })
}

#[cfg(test)]
mod tests;
