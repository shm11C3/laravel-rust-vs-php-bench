use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::Priority;

pub const HEADER: [&str; 9] = [
    "key",
    "title",
    "column",
    "priority",
    "assignee",
    "due_on",
    "estimate_minutes",
    "completed_at",
    "labels",
];

/// One task as the export writes it.
#[derive(Clone, Debug)]
pub struct TaskRow {
    pub key: String,
    pub title: String,
    pub column: String,
    pub priority: Priority,
    pub assignee: Option<String>,
    pub due_on: Option<Date>,
    pub estimate_minutes: Option<i32>,
    pub completed_at: Option<Timestamp>,
    pub labels: Vec<String>,
}

impl TaskRow {
    /// Missing values become empty fields, `completed_at` is UTC to the second, and labels are
    /// joined with `;`.
    pub fn fields(&self) -> [String; 9] {
        [
            self.key.clone(),
            self.title.clone(),
            self.column.clone(),
            serde_json::to_value(self.priority)
                .ok()
                .and_then(|value| value.as_str().map(str::to_owned))
                .unwrap_or_default(),
            self.assignee.clone().unwrap_or_default(),
            self.due_on.map(|date| date.to_string()).unwrap_or_default(),
            self.estimate_minutes
                .map(|minutes| minutes.to_string())
                .unwrap_or_default(),
            self.completed_at
                .map(|at| at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string())
                .unwrap_or_default(),
            self.labels.join(";"),
        ]
    }
}

/// The header line, then a line per task.
pub fn document<'a>(rows: impl IntoIterator<Item = &'a TaskRow>) -> String {
    let mut csv = line(HEADER);

    for row in rows {
        csv.push_str(&line(row.fields()));
    }

    csv
}

/// Fields joined with commas and ended with `\n`. A field is quoted only when it holds a comma,
/// a double quote, or a line break, with its quotes doubled.
pub fn line<S: AsRef<str>>(fields: impl IntoIterator<Item = S>) -> String {
    let mut line = fields
        .into_iter()
        .map(|field| escape(field.as_ref()))
        .collect::<Vec<_>>()
        .join(",");

    line.push('\n');

    line
}

fn escape(field: &str) -> String {
    if field.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_owned()
    }
}

#[cfg(test)]
mod tests;
