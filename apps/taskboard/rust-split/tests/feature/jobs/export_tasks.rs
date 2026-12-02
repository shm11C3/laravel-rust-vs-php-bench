use laravel::mail;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use taskboard_core::models::{Label, Priority, Role, Task, TaskStatus};
use taskboard_domain::jobs::ExportTasks;
use taskboard_domain::mail::ExportReadyMail;

use crate::support::{member_named, organization_with, project_with_board};

#[laravel::test]
async fn exports_are_written_as_csv_and_emailed(app: Application) -> laravel::Result<()> {
    let (organization, requester) = organization_with(Role::Member).await?;
    let ada = member_named(&organization, "Ada", Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let finished_at: Timestamp = "2026-12-01T10:20:30Z".parse()?;
    let open = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        number: 1,
        title: "Write, then ship",
        priority: Priority::High,
        assignee: &ada,
        due_on: date(2026, 12, 10),
        estimate_minutes: 90,
        position: 0,
    })
    .await?;
    create!(Task::factory() {
        project: &project,
        column: &columns[2],
        number: 2,
        title: "Kick off",
        position: 0,
        completed_at: finished_at,
    })
    .await?;

    for name in ["ui", "bug"] {
        let label = create!(Label::factory() { project: &project, name }).await?;

        open.labels().attach(&[label.id]).await?;
    }

    let disk = storage::fake("local")?;
    let mail = mail::fake();

    app.travel_to("2026-12-02T09:30:15Z".parse::<Timestamp>()?);

    app.job(ExportTasks {
        project: project.clone(),
        requester: requester.clone(),
        status: TaskStatus::All,
    })
    .await
    .assert_succeeded();

    let path = format!("exports/{}-20261202093015.csv", project.key);
    let csv = format!(
        "key,title,column,priority,assignee,due_on,estimate_minutes,completed_at,labels\n\
         {key}-1,\"Write, then ship\",To Do,high,Ada,2026-12-10,90,,bug;ui\n\
         {key}-2,Kick off,Done,none,,,,2026-12-01T10:20:30Z,\n",
        key = project.key
    );

    disk.assert_contents(&path, csv).await;
    mail.assert_sent_where::<ExportReadyMail>(|sent| {
        sent.has_to(&requester.email)
            && sent.mailable().path == path
            && sent.subject() == format!("Your {} task export is ready", project.key)
    });

    Ok(())
}

#[laravel::test]
async fn exports_can_cover_only_open_tasks(app: Application) -> laravel::Result<()> {
    let (organization, requester) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    create!(Task::factory() { project: &project, column: &columns[0], number: 1, title: "Open", position: 0 }).await?;
    create!(Task::factory() {
        project: &project,
        column: &columns[2],
        number: 2,
        title: "Closed",
        position: 0,
        completed_at: laravel::now(),
    })
    .await?;
    let disk = storage::fake("local")?;
    let _mail = mail::fake();

    app.travel_to("2026-12-02T09:30:15Z".parse::<Timestamp>()?);

    app.job(ExportTasks {
        project: project.clone(),
        requester,
        status: TaskStatus::Open,
    })
    .await
    .assert_succeeded();

    let path = format!("exports/{}-20261202093015.csv", project.key);

    disk.assert_contents(
        &path,
        format!(
            "key,title,column,priority,assignee,due_on,estimate_minutes,completed_at,labels\n{}-1,Open,To Do,none,,,,,\n",
            project.key
        ),
    )
    .await;

    Ok(())
}
