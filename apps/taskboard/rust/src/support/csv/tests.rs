use laravel::time::Timestamp;
use laravel::time::civil::date;

use super::{TaskRow, document, line};
use crate::models::Priority;

fn row() -> TaskRow {
    TaskRow {
        key: "WEB-12".into(),
        title: "Ship it".into(),
        column: "Done".into(),
        priority: Priority::Urgent,
        assignee: Some("Ada Lovelace".into()),
        due_on: Some(date(2026, 12, 24)),
        estimate_minutes: Some(90),
        completed_at: Some("2026-12-02T03:55:08.123Z".parse::<Timestamp>().unwrap()),
        labels: vec!["bug".into(), "ui".into()],
    }
}

#[test]
fn tasks_become_rows_in_header_order() {
    assert_eq!(
        line(row().fields()),
        "WEB-12,Ship it,Done,urgent,Ada Lovelace,2026-12-24,90,2026-12-02T03:55:08Z,bug;ui\n"
    );
}

#[test]
fn missing_values_are_empty_fields() {
    let row = TaskRow {
        assignee: None,
        due_on: None,
        estimate_minutes: None,
        completed_at: None,
        labels: vec![],
        priority: Priority::None,
        ..row()
    };

    assert_eq!(line(row.fields()), "WEB-12,Ship it,Done,none,,,,,\n");
}

#[test]
fn fields_with_commas_quotes_or_line_breaks_are_quoted() {
    assert_eq!(
        line(["a,b", "say \"hi\"", "two\nlines", "plain"]),
        "\"a,b\",\"say \"\"hi\"\"\",\"two\nlines\",plain\n"
    );
}

#[test]
fn documents_start_with_the_header() {
    let csv = document(&[row()]);
    let mut lines = csv.lines();

    assert_eq!(
        lines.next(),
        Some("key,title,column,priority,assignee,due_on,estimate_minutes,completed_at,labels")
    );
    assert!(lines.next().is_some_and(|line| line.starts_with("WEB-12,")));
    assert_eq!(lines.next(), None);
}
