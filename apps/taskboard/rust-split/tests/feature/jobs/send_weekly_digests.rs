use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use taskboard_core::models::{Role, Task, TimeEntry, User};
use taskboard_domain::jobs::SendWeeklyDigests;
use taskboard_domain::mail::WeeklyDigestMail;

use crate::support::{member_of, organization_with, project_with_board, task_in};

async fn log(user: &User, task: &Task, spent_on: Date, minutes: i32) -> laravel::Result<()> {
    create!(TimeEntry::factory() { task, user, spent_on, minutes }).await?;

    Ok(())
}

#[laravel::test]
async fn last_weeks_time_is_summed_per_project(app: Application) -> laravel::Result<()> {
    let (organization, ada) = organization_with(Role::Member).await?;
    let idle = member_of(&organization, Role::Member).await?;
    let (alpha, alpha_columns) = project_with_board(&organization).await?;
    let (beta, beta_columns) = project_with_board(&organization).await?;
    let alpha_task = task_in(&alpha, &alpha_columns[0]).await?;
    let beta_task = task_in(&beta, &beta_columns[0]).await?;

    log(&ada, &alpha_task, date(2026, 11, 30), 60).await?;
    log(&ada, &alpha_task, date(2026, 12, 3), 30).await?;
    log(&ada, &beta_task, date(2026, 12, 6), 30).await?;
    log(&ada, &beta_task, date(2026, 11, 29), 600).await?;
    log(&idle, &beta_task, date(2026, 12, 7), 45).await?;

    let mail = mail::fake();

    app.travel_to("2026-12-07T08:00:00Z".parse::<Timestamp>()?);
    app.job(SendWeeklyDigests).await.assert_succeeded();

    mail.assert_sent_times::<WeeklyDigestMail>(1);
    mail.assert_sent_where::<WeeklyDigestMail>(|sent| {
        let digest = sent.mailable();

        sent.has_to(&ada.email)
            && sent.subject() == "Your week on Taskboard: 2h 0m"
            && digest.week_start == date(2026, 11, 30)
            && digest.week_end == date(2026, 12, 6)
            && digest.total_minutes == 120
            && digest.projects.len() == 2
            && digest.projects[0].key == alpha.key
            && digest.projects[0].minutes == 90
            && digest.projects[1].key == beta.key
            && digest.projects[1].formatted == "0h 30m"
    });

    Ok(())
}

#[laravel::test]
async fn nobody_is_mailed_after_a_quiet_week(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.travel_to("2026-12-07T08:00:00Z".parse::<Timestamp>()?);
    app.job(SendWeeklyDigests).await.assert_succeeded();

    mail.assert_nothing_sent();

    Ok(())
}
