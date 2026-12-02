use std::collections::HashMap;
use std::hash::BuildHasher;

use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::Priority;
use crate::support::calendar;

/// The columns an import reads, in the order their problems are reported.
pub const COLUMNS: [&str; 7] = [
    "title",
    "description",
    "priority",
    "assignee_email",
    "due_on",
    "estimate_minutes",
    "labels",
];

/// The color of labels an import creates because the project didn't have them yet.
pub const DEFAULT_LABEL_COLOR: &str = "#64748B";

const TITLE_MAX: usize = 200;
const DESCRIPTION_MAX: usize = 20_000;
const LABEL_MAX: usize = 30;
const ESTIMATE_RANGE: std::ops::RangeInclusive<u64> = 1..=100_000;

/// A valid row, ready to become a task. `line` is its CSV record number, the header being 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportedRow {
    pub line: usize,
    pub title: String,
    pub description: Option<String>,
    pub priority: Priority,
    pub assignee_id: Option<i64>,
    pub due_on: Option<Date>,
    pub estimate_minutes: Option<i32>,
    pub labels: Vec<String>,
}

/// One problem with one row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RowError {
    pub line: usize,
    pub message: String,
}

impl RowError {
    pub fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

/// What a CSV holds: the rows that can become tasks, and every problem with the rest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Import {
    pub rows: Vec<ImportedRow>,
    pub errors: Vec<RowError>,
}

/// Reads and validates a task import. The first record is the header: columns are matched by
/// name, trimmed and case-insensitively, in any order, and unknown columns are ignored. Every
/// value is trimmed, and records with nothing in them are skipped but still numbered.
///
/// `assignees` holds the IDs of the people tasks can be assigned to, by lowercase email.
pub fn parse<S: BuildHasher>(csv: &str, assignees: &HashMap<String, i64, S>) -> Import {
    let mut records = records(csv).into_iter();

    let Some(header) = records.next() else {
        return Import::failed("The file is empty.");
    };

    let columns = columns(&header);

    if !columns.contains_key("title") {
        return Import::failed("The title column is missing.");
    }

    let mut import = Import::default();

    for (index, record) in records.enumerate() {
        if record.iter().all(|field| field.trim().is_empty()) {
            continue;
        }

        let line = index + 2;
        let values: Values = COLUMNS
            .iter()
            .map(|&column| {
                let field = columns.get(column).and_then(|&index| record.get(index));

                (column, field.map_or("", |field| field.trim()))
            })
            .collect();

        match row(line, &values, assignees) {
            Ok(row) => import.rows.push(row),
            Err(messages) => import
                .errors
                .extend(messages.into_iter().map(|message| RowError::new(line, message))),
        }
    }

    import
}

impl Import {
    fn failed(message: &str) -> Self {
        Self {
            rows: Vec::new(),
            errors: vec![RowError::new(1, message)],
        }
    }
}

/// Splits RFC 4180 CSV into records. Quoted fields may hold delimiters, line breaks, and doubled
/// quotes; lines end with `\n` or `\r\n`, and a leading UTF-8 byte order mark is dropped. An empty
/// line is a record with one empty field, so it keeps its place in the numbering.
pub fn records(csv: &str) -> Vec<Vec<String>> {
    let csv = csv.strip_prefix('\u{feff}').unwrap_or(csv);
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = csv.chars().peekable();

    while let Some(character) = chars.next() {
        match character {
            '"' if quoted => {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            }
            '"' if field.is_empty() => quoted = true,
            ',' if !quoted => record.push(std::mem::take(&mut field)),
            '\r' if !quoted && chars.peek() == Some(&'\n') => {}
            '\n' if !quoted => {
                record.push(std::mem::take(&mut field));
                records.push(std::mem::take(&mut record));
            }
            _ => field.push(character),
        }
    }

    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }

    records
}

/// The index of each known column, by name. When a name repeats, the first column wins.
fn columns(header: &[String]) -> HashMap<&'static str, usize> {
    let mut columns = HashMap::new();

    for (index, name) in header.iter().enumerate() {
        let name = name.trim().to_lowercase();

        if let Some(&column) = COLUMNS.iter().find(|&&column| column == name) {
            columns.entry(column).or_insert(index);
        }
    }

    columns
}

/// A record's trimmed value for each known column, blank when the file doesn't have the column.
type Values<'a> = HashMap<&'static str, &'a str>;

/// Checks one row's values column by column, collecting every problem in column order.
fn row<S: BuildHasher>(
    line: usize,
    values: &Values<'_>,
    assignees: &HashMap<String, i64, S>,
) -> Result<ImportedRow, Vec<String>> {
    let value = |column: &str| values.get(column).copied().unwrap_or_default();
    let mut errors = Vec::new();

    let title = value("title");
    if title.is_empty() {
        errors.push("The title is required.".to_owned());
    } else if title.chars().count() > TITLE_MAX {
        errors.push(format!("The title may not be longer than {TITLE_MAX} characters."));
    }

    let description = Some(value("description")).filter(|description| !description.is_empty());
    if description.is_some_and(|description| description.chars().count() > DESCRIPTION_MAX) {
        errors.push(format!(
            "The description may not be longer than {DESCRIPTION_MAX} characters."
        ));
    }

    let priority = priority(value("priority"));
    if priority.is_none() {
        errors.push("The priority must be one of none, low, medium, high, urgent.".to_owned());
    }

    let email = value("assignee_email");
    let assignee_id = assignees.get(&email.to_lowercase()).copied();
    if !email.is_empty() && assignee_id.is_none() {
        errors.push(format!("No one who can be assigned tasks has the email {email}."));
    }

    let due_on = Some(value("due_on")).filter(|due_on| !due_on.is_empty());
    let parsed_due_on = due_on.and_then(calendar::parse_date);
    if due_on.is_some() && parsed_due_on.is_none() {
        errors.push("The due date must be a date in YYYY-MM-DD format.".to_owned());
    }

    let estimate = Some(value("estimate_minutes")).filter(|estimate| !estimate.is_empty());
    let estimate_minutes = estimate.and_then(minutes);
    if estimate.is_some() && estimate_minutes.is_none() {
        errors.push(format!(
            "The estimate must be a whole number of minutes between {} and {}.",
            ESTIMATE_RANGE.start(),
            ESTIMATE_RANGE.end()
        ));
    }

    let labels = labels(value("labels"));
    if labels.iter().any(|name| name.chars().count() > LABEL_MAX) {
        errors.push(format!("Label names may not be longer than {LABEL_MAX} characters."));
    }

    if !errors.is_empty() {
        return Err(errors);
    }

    Ok(ImportedRow {
        line,
        title: title.to_owned(),
        description: description.map(str::to_owned),
        priority: priority.unwrap_or_default(),
        assignee_id,
        due_on: parsed_due_on,
        estimate_minutes,
        labels,
    })
}

/// A priority by name in any letter case; blank means none.
fn priority(value: &str) -> Option<Priority> {
    match value.to_lowercase().as_str() {
        "" | "none" => Some(Priority::None),
        "low" => Some(Priority::Low),
        "medium" => Some(Priority::Medium),
        "high" => Some(Priority::High),
        "urgent" => Some(Priority::Urgent),
        _ => None,
    }
}

/// Digits only, within the estimate's range.
fn minutes(value: &str) -> Option<i32> {
    if !value.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }

    let minutes: u64 = value.parse().ok().filter(|minutes| ESTIMATE_RANGE.contains(minutes))?;

    i32::try_from(minutes).ok()
}

/// Label names separated by `;`, trimmed, without blanks or repeats.
fn labels(value: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();

    for name in value.split(';').map(str::trim).filter(|name| !name.is_empty()) {
        if !names.iter().any(|existing| existing == name) {
            names.push(name.to_owned());
        }
    }

    names
}

#[cfg(test)]
mod tests;
