use app::events::{TaskAssigned, TaskCreated};
use app::jobs::ImportTasks;
use app::mail::{ImportFailedMail, ImportFinishedMail};
use app::models::{Column, Label, Priority, Role, Task};
use app::support::import::RowError;
use laravel::event;
use laravel::mail;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

use crate::support::{member_of, organization_with, project_with_board};

const PATH: &str = "imports/tasks.csv";

#[laravel::test]
async fn valid_rows_become_tasks_in_the_first_column(app: Application) -> laravel::Result<()> {
    let (organization, requester) = organization_with(Role::Member).await?;
    let mut ada = member_of(&organization, Role::Member).await?;
    update!(ada {
        email: "ada@example.com"
    })
    .await?;
    let (project, columns) = project_with_board(&organization).await?;
    let existing = create!(Label::factory() { project: &project, name: "bug", color: "#FF0000" }).await?;
    let disk = storage::fake("local")?;
    let mail = mail::fake();
    let events = event::fake();

    disk.put(
        PATH,
        "\u{feff}title,priority,assignee_email,due_on,estimate_minutes,labels\r\n\
         Fix login,High,ADA@example.com,2026-12-24,90,bug;ui\r\n\
         \r\n\
         ,low,,,,\r\n\
         Write docs,,,,,\r\n",
    )
    .await?;

    app.job(ImportTasks {
        project: project.clone(),
        requester: requester.clone(),
        path: PATH.to_owned(),
    })
    .await
    .assert_succeeded();

    let tasks = project.tasks().with(Task::labels).order_by(Task::number).get().await?;

    assert_eq!(tasks.len(), 2);
    assert_eq!(tasks[0].title, "Fix login");
    assert_eq!(tasks[0].priority, Priority::High);
    assert_eq!(tasks[0].assignee_id, Some(ada.id));
    assert_eq!(tasks[0].due_on, Some(date(2026, 12, 24)));
    assert_eq!(tasks[0].estimate_minutes, Some(90));
    assert_eq!(tasks[0].column_id, columns[0].id);
    assert_eq!(tasks[0].reporter_id, requester.id);
    assert_eq!(tasks[1].title, "Write docs");
    assert_eq!(tasks[1].position, 1);

    let mut labels: Vec<(String, String)> = tasks[0]
        .labels
        .iter()
        .map(|label| (label.name.clone(), label.color.clone()))
        .collect();
    labels.sort();

    assert_eq!(
        labels,
        vec![
            ("bug".to_owned(), "#FF0000".to_owned()),
            ("ui".to_owned(), "#64748B".to_owned()),
        ]
    );
    assert_eq!(project.labels().count().await?, 2);
    assert!(Label::find(existing.id).await?.is_some());

    events.assert_dispatched_times::<TaskCreated>(2);
    events.assert_dispatched_where::<TaskAssigned>(|event| event.to == Some(ada.id));
    disk.assert_missing(PATH).await;
    mail.assert_sent_where::<ImportFinishedMail>(|sent| {
        sent.has_to(&requester.email)
            && sent.mailable().created == 2
            && sent.mailable().problems == vec![RowError::new(4, "The title is required.")]
            && sent.subject() == format!("Your {} task import finished", project.key)
    });

    Ok(())
}

#[laravel::test]
async fn files_without_a_title_column_create_nothing(app: Application) -> laravel::Result<()> {
    let (organization, requester) = organization_with(Role::Member).await?;
    let (project, _) = project_with_board(&organization).await?;
    let disk = storage::fake("local")?;
    let mail = mail::fake();

    disk.put(PATH, "name,priority\nOne,high\n").await?;

    app.job(ImportTasks {
        project: project.clone(),
        requester,
        path: PATH.to_owned(),
    })
    .await
    .assert_succeeded();

    assert_eq!(project.tasks().count().await?, 0);
    mail.assert_sent_where::<ImportFinishedMail>(|sent| {
        sent.mailable().created == 0
            && sent.mailable().problems == vec![RowError::new(1, "The title column is missing.")]
    });

    Ok(())
}

#[laravel::test]
async fn rows_past_the_wip_limit_fail_and_leave_no_labels_behind(app: Application) -> laravel::Result<()> {
    let (organization, requester) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let mut first = columns[0].clone();
    update!(first { wip_limit: 1 }).await?;
    let disk = storage::fake("local")?;
    let mail = mail::fake();

    disk.put(
        PATH,
        "title,labels,assignee_email\nFirst,a\nSecond,b\nThird,,nobody@example.com\n",
    )
    .await?;

    app.job(ImportTasks {
        project: project.clone(),
        requester,
        path: PATH.to_owned(),
    })
    .await
    .assert_succeeded();

    assert_eq!(project.tasks().count().await?, 1);
    assert_eq!(project.labels().pluck(Label::name).await?, vec!["a".to_owned()]);
    assert_eq!(Column::find_or_fail(first.id).await?.wip_limit, Some(1));
    mail.assert_sent_where::<ImportFinishedMail>(|sent| {
        sent.mailable().created == 1
            && sent.mailable().problems
                == vec![
                    RowError::new(3, "This column has reached its WIP limit."),
                    RowError::new(4, "No one who can be assigned tasks has the email nobody@example.com."),
                ]
    });

    Ok(())
}

#[laravel::test]
async fn guests_cannot_be_assigned_imported_tasks(app: Application) -> laravel::Result<()> {
    let (organization, requester) = organization_with(Role::Member).await?;
    let mut guest = member_of(&organization, Role::Guest).await?;
    update!(guest {
        email: "guest@example.com"
    })
    .await?;
    let (project, _) = project_with_board(&organization).await?;
    let disk = storage::fake("local")?;
    let mail = mail::fake();

    disk.put(PATH, "title,assignee_email\nOne,guest@example.com\n").await?;

    app.job(ImportTasks {
        project: project.clone(),
        requester,
        path: PATH.to_owned(),
    })
    .await
    .assert_succeeded();

    assert_eq!(project.tasks().count().await?, 0);
    mail.assert_sent_where::<ImportFinishedMail>(|sent| sent.mailable().problems.len() == 1);

    Ok(())
}

#[laravel::test]
async fn spreadsheet_exports_in_other_encodings_and_delimiters_import(app: Application) -> laravel::Result<()> {
    let (organization, requester) = organization_with(Role::Member).await?;
    let (project, _) = project_with_board(&organization).await?;
    let disk = storage::fake("local")?;
    let _mail = mail::fake();
    // "title<TAB>labels" and "件名<TAB>ui" as Excel writes tab delimited text: UTF-16 with a BOM...
    let text: Vec<u8> = [0xFF, 0xFE]
        .into_iter()
        .chain(
            "title\tlabels\r\n件名\tui\r\n"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        )
        .collect();

    disk.put(PATH, text).await?;

    app.job(ImportTasks {
        project: project.clone(),
        requester,
        path: PATH.to_owned(),
    })
    .await
    .assert_succeeded();

    let task = project.tasks().with(Task::labels).first_or_fail().await?;

    assert_eq!(task.title, "件名");
    assert_eq!(task.labels[0].name, "ui");

    Ok(())
}

#[laravel::test]
async fn a_failed_import_removes_the_upload_and_tells_the_requester(_app: Application) -> laravel::Result<()> {
    let (organization, requester) = organization_with(Role::Member).await?;
    let (project, _) = project_with_board(&organization).await?;
    let disk = storage::fake("local")?;
    let mail = mail::fake();

    // The upload is missing, so reading it fails...
    let result = ImportTasks {
        project: project.clone(),
        requester: requester.clone(),
        path: PATH.to_owned(),
    }
    .dispatch()
    .await;

    assert!(result.is_err());
    disk.assert_missing(PATH).await;
    mail.assert_sent_where::<ImportFailedMail>(|sent| {
        sent.has_to(&requester.email) && sent.subject() == format!("Your {} task import failed", project.key)
    });
    mail.assert_not_sent::<ImportFinishedMail>();

    Ok(())
}
