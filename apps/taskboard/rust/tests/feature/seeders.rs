use app::models::{Activity, ApiToken, Milestone, Organization, Project, Task, TaskDependency, TaskTemplate, User};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_demo_workspace_seeds_every_feature(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let owner = User::first_where(User::email.eq("test@example.com"))
        .await?
        .or_abort(404)?;
    let acme = Organization::first_where(Organization::name.eq("Acme"))
        .await?
        .or_abort(404)?;
    let website = Project::first_where(Project::key.eq("WEB")).await?.or_abort(404)?;

    assert_eq!(acme.memberships().count().await?, 5);
    assert_eq!(website.milestones().count().await?, 3);
    assert_eq!(website.task_templates().count().await?, 2);
    assert!(website.tasks().count().await? >= 9);
    assert_eq!(TaskDependency::query().count().await?, 3);
    assert_eq!(
        Milestone::query()
            .filter(Milestone::closed_at.is_not_null())
            .count()
            .await?,
        1
    );
    assert!(TaskTemplate::query().count().await? > 0);
    assert_eq!(ApiToken::query().count().await?, 0);
    // The demo goes through the app's own actions, so its activity and notifications are real...
    assert!(owner.notifications().count().await? > 0);
    assert!(Activity::query().count().await? > 0);

    let blocked = Task::first_where(Task::title.eq("Announce the launch"))
        .await?
        .or_abort(404)?;

    assert!(blocked.is_blocked().await?);

    let weekend = Organization::first_where(Organization::name.eq("Weekend Hacks"))
        .await?
        .or_abort(404)?;
    let usage = weekend.usage().await?;

    assert_eq!((usage.projects, usage.members), (3, 5));
    assert!(!weekend.has_room_for_project().await?);

    Ok(())
}
