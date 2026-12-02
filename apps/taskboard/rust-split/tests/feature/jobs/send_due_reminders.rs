use laravel::db::Json;
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, date};
use taskboard_core::models::{
    ActionType, AutomationRule, NotificationKind, Priority, Project, Role, RuleAction, Task, Trigger, User,
    UserNotification,
};
use taskboard_listeners::jobs::SendDueReminders;
use taskboard_listeners::mail::DueReminderMail;

use crate::support::{member_of, organization_with, project_with_board};

async fn living_in(organization: &taskboard_core::models::Organization, timezone: &str) -> laravel::Result<User> {
    let mut user = member_of(organization, Role::Member).await?;

    update!(user { timezone }).await?;

    Ok(user)
}

async fn due(
    project: &Project,
    column: &taskboard_core::models::Column,
    assignee: Option<&User>,
    due_on: Date,
) -> laravel::Result<Task> {
    create!(Task::factory() {
        project,
        column,
        assignee_id: assignee.map(|user| user.id),
        due_on,
        position: 0,
    })
    .await
}

#[laravel::test]
async fn assignees_are_reminded_the_day_before_where_they_live(app: Application) -> laravel::Result<()> {
    let (organization, utc) = organization_with(Role::Member).await?;
    let tokyo = living_in(&organization, "Asia/Tokyo").await?;
    let honolulu = living_in(&organization, "Pacific/Honolulu").await?;
    let (project, columns) = project_with_board(&organization).await?;
    let tomorrow = date(2026, 12, 3);

    let for_utc = due(&project, &columns[0], Some(&utc), tomorrow).await?;
    let for_tokyo = due(&project, &columns[0], Some(&tokyo), tomorrow).await?;
    let for_honolulu = due(&project, &columns[0], Some(&honolulu), date(2026, 12, 2)).await?;
    due(&project, &columns[0], Some(&honolulu), tomorrow).await?;

    let mail = mail::fake();

    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>()?);
    app.job(SendDueReminders).await.assert_succeeded();

    let mut reminded = UserNotification::query()
        .filter(UserNotification::kind.eq(NotificationKind::DueSoon))
        .pluck(UserNotification::task_id)
        .await?;

    reminded.sort_unstable();

    assert_eq!(reminded, [Some(for_utc.id), Some(for_tokyo.id), Some(for_honolulu.id)]);
    mail.assert_sent_times::<DueReminderMail>(3);
    mail.assert_sent_where::<DueReminderMail>(|sent| {
        sent.has_to(&tokyo.email) && sent.subject() == format!("{} is due tomorrow", for_tokyo.key(&project))
    });

    let notification = UserNotification::query()
        .filter(UserNotification::user_id.eq(utc.id))
        .first_or_fail()
        .await?;

    assert_eq!(notification.data.actor_name, None);

    Ok(())
}

#[laravel::test]
async fn finished_unassigned_and_archived_work_is_not_reminded(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let (mut archived, archived_columns) = project_with_board(&organization).await?;
    let tomorrow = date(2026, 12, 3);

    update!(archived {
        archived_at: laravel::now()
    })
    .await?;

    let mut finished = due(&project, &columns[2], Some(&member), tomorrow).await?;
    update!(finished {
        completed_at: laravel::now()
    })
    .await?;
    due(&project, &columns[0], None, tomorrow).await?;
    due(&archived, &archived_columns[0], Some(&member), tomorrow).await?;

    let mail = mail::fake();

    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>()?);
    app.job(SendDueReminders).await.assert_succeeded();

    assert_eq!(UserNotification::query().count().await?, 0);
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn due_soon_rules_run_for_reminded_tasks(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let task = due(&project, &columns[0], Some(&member), date(2026, 12, 3)).await?;
    let later = due(&project, &columns[0], Some(&member), date(2026, 12, 9)).await?;

    create!(AutomationRule::factory() {
        organization: &organization,
        project: &project,
        trigger: Trigger::DueSoon,
        actions: Json(vec![RuleAction { kind: ActionType::SetPriority, value: json!("urgent") }]),
        enabled: true,
    })
    .await?;

    let _mail = mail::fake();

    app.travel_to("2026-12-02T08:00:00Z".parse::<Timestamp>()?);
    app.job(SendDueReminders).await.assert_succeeded();

    assert_eq!(Task::find_or_fail(task.id).await?.priority, Priority::Urgent);
    assert_eq!(Task::find_or_fail(later.id).await?.priority, Priority::None);

    Ok(())
}
