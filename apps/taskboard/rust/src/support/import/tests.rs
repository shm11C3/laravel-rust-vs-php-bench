use std::collections::HashMap;

use laravel::time::civil::date;

use super::{Import, ImportedRow, RowError, decode, delimiter, parse, records};
use crate::models::Priority;

fn assignees() -> HashMap<String, i64> {
    HashMap::from([("ada@example.com".to_owned(), 7)])
}

fn messages(import: &Import) -> Vec<(usize, &str)> {
    import
        .errors
        .iter()
        .map(|error| (error.line, error.message.as_str()))
        .collect()
}

#[test]
fn records_split_on_commas_and_line_breaks() {
    assert_eq!(
        records("a,b\nc,d\n"),
        vec![
            vec!["a".to_owned(), "b".to_owned()],
            vec!["c".to_owned(), "d".to_owned()]
        ]
    );
}

#[test]
fn quoted_fields_hold_commas_quotes_and_line_breaks() {
    assert_eq!(
        records("\"a, b\",\"say \"\"hi\"\"\",\"two\nlines\"\r\nnext"),
        vec![
            vec!["a, b".to_owned(), "say \"hi\"".to_owned(), "two\nlines".to_owned()],
            vec!["next".to_owned()],
        ]
    );
}

#[test]
fn crlf_lines_and_a_byte_order_mark_are_handled() {
    assert_eq!(
        records("\u{feff}title\r\nOne\r\n"),
        vec![vec!["title".to_owned()], vec!["One".to_owned()]]
    );
}

#[test]
fn empty_lines_are_records_and_trailing_commas_add_empty_fields() {
    assert_eq!(
        records("a\n\nb,\n"),
        vec![
            vec!["a".to_owned()],
            vec![String::new()],
            vec!["b".to_owned(), String::new()]
        ]
    );
    assert_eq!(records(""), Vec::<Vec<String>>::new());
}

#[test]
fn valid_rows_become_tasks() {
    let csv = "Title,Priority,Assignee_Email,due_on,estimate_minutes,labels,description\n\
               Ship it,HIGH,Ada@Example.com,2026-12-24,90, ui ; bug;ui ,Before the holidays\n";

    let import = parse(csv, &assignees());

    assert_eq!(import.errors, vec![]);
    assert_eq!(
        import.rows,
        vec![ImportedRow {
            line: 2,
            title: "Ship it".to_owned(),
            description: Some("Before the holidays".to_owned()),
            priority: Priority::High,
            assignee_id: Some(7),
            due_on: Some(date(2026, 12, 24)),
            estimate_minutes: Some(90),
            labels: vec!["ui".to_owned(), "bug".to_owned()],
        }]
    );
}

#[test]
fn blank_values_mean_nothing_was_given() {
    let import = parse(
        "title,description,priority,assignee_email\n  Plain  , , ,\n",
        &assignees(),
    );

    assert_eq!(
        import.rows,
        vec![ImportedRow {
            line: 2,
            title: "Plain".to_owned(),
            ..ImportedRow::default()
        }]
    );
}

#[test]
fn columns_may_come_in_any_order_and_unknown_ones_are_ignored() {
    let import = parse("notes,labels,TITLE\nignored,a,First\n", &assignees());

    assert_eq!(import.rows[0].title, "First");
    assert_eq!(import.rows[0].labels, vec!["a".to_owned()]);
}

#[test]
fn the_first_of_two_columns_with_the_same_name_wins() {
    let import = parse("title,title\nFirst,Second\n", &assignees());

    assert_eq!(import.rows[0].title, "First");
}

#[test]
fn an_empty_file_is_reported_on_line_one() {
    assert_eq!(
        parse("", &assignees()).errors,
        vec![RowError::new(1, "The file is empty.")]
    );
    assert_eq!(
        parse("\u{feff}", &assignees()).errors,
        vec![RowError::new(1, "The file is empty.")]
    );
}

#[test]
fn a_missing_title_column_stops_the_import() {
    let import = parse("name,priority\nOne,high\n", &assignees());

    assert_eq!(import.rows, vec![]);
    assert_eq!(import.errors, vec![RowError::new(1, "The title column is missing.")]);
}

#[test]
fn blank_records_are_skipped_but_still_numbered() {
    let import = parse("title\nOne\n\n , \nTwo\n", &assignees());

    assert_eq!(import.rows.iter().map(|row| row.line).collect::<Vec<_>>(), vec![2, 5]);
}

#[test]
fn line_numbers_count_records_rather_than_physical_lines() {
    let import = parse("title,description\nOne,\"two\nlines\"\n,missing title\n", &assignees());

    assert_eq!(messages(&import), vec![(3, "The title is required.")]);
}

#[test]
fn every_problem_with_a_row_is_reported_in_column_order() {
    let csv = format!(
        "labels,estimate_minutes,due_on,assignee_email,priority,description,title\n{},0,2026-02-30,bob@example.com,someday,{},\n",
        "x".repeat(31),
        "d".repeat(20_001),
    );

    let import = parse(&csv, &assignees());

    assert_eq!(import.rows, vec![]);
    assert_eq!(
        messages(&import),
        vec![
            (2, "The title is required."),
            (2, "The description may not be longer than 20000 characters."),
            (2, "The priority must be one of none, low, medium, high, urgent."),
            (2, "No one who can be assigned tasks has the email bob@example.com."),
            (2, "The due date must be a date in YYYY-MM-DD format."),
            (
                2,
                "The estimate must be a whole number of minutes between 1 and 100000."
            ),
            (2, "Label names may not be longer than 30 characters."),
        ]
    );
}

#[test]
fn titles_are_limited_to_two_hundred_characters() {
    let csv = format!("title\n{}\n{}\n", "t".repeat(200), "t".repeat(201));

    let import = parse(&csv, &assignees());

    assert_eq!(import.rows.len(), 1);
    assert_eq!(
        messages(&import),
        vec![(3, "The title may not be longer than 200 characters.")]
    );
}

#[test]
fn due_dates_must_be_written_as_year_month_day() {
    let import = parse("title,due_on\nA,2026-1-5\nB,05/01/2026\nC,2028-02-29\n", &assignees());

    assert_eq!(
        messages(&import).iter().map(|(line, _)| *line).collect::<Vec<_>>(),
        vec![2, 3]
    );
    assert_eq!(import.rows[0].due_on, Some(date(2028, 2, 29)));
}

#[test]
fn estimates_must_be_whole_minutes_in_range() {
    let import = parse(
        "title,estimate_minutes\nA,1\nB,100000\nC,100001\nD,1.5\nE,-3\nF,99999999999999999999\nG,007\n",
        &assignees(),
    );

    assert_eq!(
        import.rows.iter().map(|row| row.estimate_minutes).collect::<Vec<_>>(),
        vec![Some(1), Some(100_000), Some(7)]
    );
    assert_eq!(
        messages(&import).iter().map(|(line, _)| *line).collect::<Vec<_>>(),
        vec![4, 5, 6, 7]
    );
}

#[test]
fn rows_that_are_short_of_fields_read_as_blank() {
    let import = parse("title,priority,labels\nOnly a title\n", &assignees());

    assert_eq!(import.rows[0].priority, Priority::None);
    assert_eq!(import.rows[0].labels, Vec::<String>::new());
}

#[test]
fn utf8_files_decode_with_or_without_a_byte_order_mark() {
    assert_eq!(decode("title\nÉté".as_bytes()), "title\nÉté");
    assert_eq!(decode(b"\xEF\xBB\xBFtitle"), "title");
}

#[test]
fn utf16_files_with_a_byte_order_mark_decode() {
    let little_endian: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain("title\n件名".encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let big_endian: Vec<u8> = [0xFE, 0xFF]
        .into_iter()
        .chain("title".encode_utf16().flat_map(u16::to_be_bytes))
        .collect();

    assert_eq!(decode(&little_endian), "title\n件名");
    assert_eq!(decode(&big_endian), "title");
}

#[test]
fn files_that_are_not_utf8_are_read_as_shift_jis() {
    // "件名" in Shift_JIS...
    assert_eq!(decode(b"title\n\x8C\x8F\x96\xBC"), "title\n件名");
}

#[test]
fn the_header_chooses_the_delimiter() {
    assert_eq!(delimiter("title,labels\n"), ',');
    assert_eq!(delimiter("title\tpriority\tlabels\n"), '\t');
    assert_eq!(delimiter("title;priority\n"), ';');
    assert_eq!(delimiter("title\n"), ',');
    assert_eq!(delimiter(""), ',');
}

#[test]
fn delimiters_in_quoted_header_fields_do_not_count() {
    assert_eq!(delimiter("\"a;b;c\",title\n"), ',');
}

#[test]
fn tab_delimited_text_imports_like_csv() {
    let import = parse("title\tlabels\nShip it\tui;api\n", &assignees());

    assert_eq!(import.rows[0].title, "Ship it");
    assert_eq!(import.rows[0].labels, vec!["ui".to_owned(), "api".to_owned()]);
}

#[test]
fn semicolon_separated_files_import_with_quoted_label_lists() {
    let import = parse("title;labels\nShip it;\"ui;api\"\n", &assignees());

    assert_eq!(import.rows[0].labels, vec!["ui".to_owned(), "api".to_owned()]);
}
