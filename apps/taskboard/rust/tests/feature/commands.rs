use app::mail::ImportFinishedMail;
use app::models::{ApiToken, Organization, Plan, Project, Role, Task, User};
use laravel::mail;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::{member_of, organization_with, project_in, project_with_board};

#[laravel::test]
async fn pruning_tokens_deletes_those_expired_over_a_day_ago(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let long_gone = create!(ApiToken::factory() { user: &user, expires_at: laravel::now().minus(2.days()) }).await?;
    let just_expired =
        create!(ApiToken::factory() { user: &user, expires_at: laravel::now().minus(1.hours()) }).await?;
    let current = create!(ApiToken::factory() { user: &user, expires_at: laravel::now().plus(1.days()) }).await?;
    let forever = create!(ApiToken::factory() { user: &user }).await?;

    app.command("tokens:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Pruned 1 expired API tokens.");

    assert!(ApiToken::find(long_gone.id).await?.is_none());

    for token in [&just_expired, &current, &forever] {
        assert!(ApiToken::find(token.id).await?.is_some());
    }

    app.command("tokens:prune --hours=0").await.assert_successful();

    assert!(ApiToken::find(just_expired.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn revoking_tokens_deletes_every_token_of_the_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;
    let other = ApiToken::factory().create().await?;
    create!(ApiToken::factory() { user: &user }).await?;
    create!(ApiToken::factory() { user: &user }).await?;

    app.command("tokens:revoke ada@example.com")
        .expects_confirmation("Revoke 2 API tokens of ada@example.com?", false)
        .await
        .assert_successful();

    assert_eq!(user.api_tokens().count().await?, 2);

    app.command("tokens:revoke ADA@example.com --force")
        .await
        .assert_successful()
        .assert_error_output_contains("Revoked 2 API tokens of ada@example.com.");

    assert_eq!(user.api_tokens().count().await?, 0);
    assert!(ApiToken::find(other.id).await?.is_some());

    app.command("tokens:revoke nobody@example.com --force")
        .await
        .assert_exit_code(1);

    Ok(())
}

#[laravel::test]
async fn pruning_imports_removes_abandoned_uploads(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    disk.put("imports/abandoned.csv", "title\nOne\n").await?;
    disk.put("exports/WEB-1.csv", "key\n").await?;

    app.command("imports:prune").await.assert_successful();

    disk.assert_exists("imports/abandoned.csv").await;

    app.travel(25.hours());

    app.command("imports:prune")
        .await
        .assert_successful()
        .assert_error_output_contains("Pruned 1 abandoned imports.");

    disk.assert_missing("imports/abandoned.csv").await;
    disk.assert_exists("exports/WEB-1.csv").await;

    Ok(())
}

#[laravel::test]
async fn the_plan_report_lists_organizations_over_their_limits(app: Application) -> laravel::Result<()> {
    let (mut crowded, _) = organization_with(Role::Owner).await?;
    update!(crowded {
        name: "Crowded",
        plan: Plan::Free
    })
    .await?;

    for _ in 0..4 {
        project_in(&crowded).await?;
    }

    let (mut roomy, _) = organization_with(Role::Owner).await?;
    update!(roomy {
        name: "Roomy",
        plan: Plan::Business
    })
    .await?;

    for _ in 0..4 {
        project_in(&roomy).await?;
    }

    app.command("plans:report")
        .await
        .assert_successful()
        .assert_output_contains("Crowded")
        .assert_output_contains("4 / 3")
        .assert_output_missing("Roomy");

    Ok(())
}

#[laravel::test]
async fn the_plan_report_says_when_everyone_fits(app: Application) -> laravel::Result<()> {
    Organization::factory().create().await?;

    app.command("plans:report")
        .await
        .assert_successful()
        .assert_error_output_contains("Every organization is within its plan.");

    Ok(())
}

#[laravel::test]
async fn tasks_can_be_imported_from_the_command_line(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let mut requester = member_of(&organization, Role::Member).await?;
    update!(requester {
        email: "grace@example.com"
    })
    .await?;
    let (project, _) = project_with_board(&organization).await?;
    let _disk = storage::fake("local")?;
    let mail = mail::fake();
    let file = std::env::temp_dir().join(format!("taskboard-import-{}.csv", project.id));

    tokio::fs::write(&file, "title\nFrom the shell\n").await?;

    app.command_args([
        "tasks:import",
        &project.key.to_lowercase(),
        &file.display().to_string(),
        "--as",
        "grace@example.com",
    ])
    .await
    .assert_successful();

    tokio::fs::remove_file(&file).await?;

    let task = Task::first_where(Task::project_id.eq(project.id))
        .await?
        .or_abort(404)?;

    assert_eq!(task.title, "From the shell");
    assert_eq!(task.reporter_id, requester.id);
    mail.assert_sent_where::<ImportFinishedMail>(|sent| sent.has_to("grace@example.com"));

    Ok(())
}

#[laravel::test]
async fn command_line_imports_need_someone_who_can_see_the_project(app: Application) -> laravel::Result<()> {
    let project = Project::factory().private().create().await?;
    create!(User::factory() { email: "stranger@example.com" }).await?;
    let file = std::env::temp_dir().join(format!("taskboard-refused-{}.csv", project.id));

    tokio::fs::write(&file, "title\nNope\n").await?;

    app.command_args([
        "tasks:import",
        &project.id.to_string(),
        &file.display().to_string(),
        "--as",
        "stranger@example.com",
    ])
    .await
    .assert_exit_code(1);
    app.command_args([
        "tasks:import",
        "NOPE",
        &file.display().to_string(),
        "--as",
        "stranger@example.com",
    ])
    .await
    .assert_exit_code(1);

    tokio::fs::remove_file(&file).await?;

    assert_eq!(Task::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn checking_an_import_lists_its_problems_without_creating_anything(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let mut requester = member_of(&organization, Role::Member).await?;
    update!(requester {
        email: "grace@example.com"
    })
    .await?;
    let (project, _) = project_with_board(&organization).await?;
    let file = std::env::temp_dir().join(format!("taskboard-check-{}.csv", project.id));

    tokio::fs::write(&file, "title,priority\nGood,high\n,someday\n").await?;

    app.command_args([
        "tasks:import",
        &project.id.to_string(),
        &file.display().to_string(),
        "--as",
        "grace@example.com",
        "--check",
    ])
    .await
    .assert_exit_code(1)
    .assert_output_contains("The title is required.")
    .assert_output_contains("The priority must be one of none, low, medium, high, urgent.");

    tokio::fs::write(&file, "title\nGood\n").await?;

    app.command_args([
        "tasks:import",
        &project.id.to_string(),
        &file.display().to_string(),
        "--as",
        "grace@example.com",
        "--check",
    ])
    .await
    .assert_successful()
    .assert_error_output_contains("All 1 rows can be imported.");

    tokio::fs::remove_file(&file).await?;

    assert_eq!(project.tasks().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn tokens_can_be_listed_for_a_user(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;
    create!(ApiToken::factory().abilities(&[app::models::Ability::Read]) { user: &user, name: "Deploy bot" }).await?;
    create!(ApiToken::factory().expired() { user: &user, name: "Old laptop" }).await?;

    app.command("tokens:list ada@example.com")
        .await
        .assert_successful()
        .assert_output_contains("Deploy bot")
        .assert_output_contains("read")
        .assert_output_contains("never")
        .assert_output_contains("Old laptop")
        .assert_output_contains("expired");

    app.command("tokens:list nobody@example.com").await.assert_exit_code(1);

    Ok(())
}
