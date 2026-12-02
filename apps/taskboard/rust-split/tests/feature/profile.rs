use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use taskboard_core::models::{Membership, ProjectMember, Role, Task, User};
use taskboard_domain::mail::VerifyEmailMail;

use crate::support::{InertiaVisit, member_of, organization_with, project_with_board, task_in};

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/profile").await.assert_redirect_to("/login");
    app.put("/profile")
        .inertia(json!({ "name": "Ada" }))
        .await
        .assert_redirect_to("/login");
    app.put("/profile/password")
        .inertia(json!({}))
        .await
        .assert_redirect_to("/login");
    app.delete("/profile")
        .inertia(json!({ "password": "password" }))
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn the_profile_page_shows_the_user_and_the_timezones(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Ada", timezone: "Asia/Tokyo" }).await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Profile/Edit")
        .equals(
            "user",
            json!({
                "id": user.id,
                "name": "Ada",
                "email": user.email,
                "timezone": "Asia/Tokyo",
                "email_verified_at": user.email_verified_at,
            }),
        )
        .satisfies("timezones", |zones: Vec<String>| {
            zones.contains(&"UTC".to_owned()) && zones.contains(&"Asia/Tokyo".to_owned()) && zones.is_sorted()
        });

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_name_and_timezone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    app.put("/profile")
        .acting_as(&user)
        .inertia(json!({ "name": "Ada King", "email": user.email, "timezone": "Europe/London" }))
        .await
        .assert_redirect_to("/profile")
        .assert_session_has("success", "Profile updated.");

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(
        (user.name.as_str(), user.timezone.as_str()),
        ("Ada King", "Europe/London")
    );
    assert!(user.email_verified_at.is_some());
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_new_email_address_has_to_be_verified_again(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    app.put("/profile")
        .acting_as(&user)
        .inertia(json!({ "name": user.name, "email": "New@Example.com", "timezone": "UTC" }))
        .await
        .assert_redirect_to("/profile");

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.email, "new@example.com");
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_where::<VerifyEmailMail>(|queued| {
        queued.has_to("new@example.com") && queued.mailable().url.contains(&format!("/email/verify/{}/", user.id))
    });

    Ok(())
}

#[laravel::test]
async fn profiles_need_a_name_a_free_email_and_a_known_timezone(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .inertia(json!({ "name": "a".repeat(101), "email": other.email, "timezone": "Mars/Olympus" }))
        .await
        .assert_redirect_back_with_errors(&["name", "email", "timezone"]);

    app.put("/profile")
        .acting_as(&user)
        .from("/profile")
        .inertia(json!({ "name": "", "email": "not-an-email", "timezone": "" }))
        .await
        .assert_redirect_back_with_errors(&["name", "email", "timezone"]);

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/profile/password")
        .acting_as(&user)
        .inertia(json!({
            "current_password": "password",
            "password": "new-password",
            "password_confirmation": "new-password",
        }))
        .await
        .assert_redirect_to("/profile")
        .assert_session_has("success", "Password updated.");

    app.post("/login")
        .inertia(json!({ "email": user.email, "password": "new-password" }))
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn changing_the_password_needs_the_current_one_and_a_confirmed_new_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/profile/password")
        .acting_as(&user)
        .from("/profile")
        .inertia(json!({
            "current_password": "wrong",
            "password": "short",
            "password_confirmation": "other",
        }))
        .await
        .assert_redirect_back_with_errors(&["current_password", "password"]);

    Ok(())
}

#[laravel::test]
async fn deleting_the_account_needs_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/profile")
        .acting_as(&user)
        .from("/profile")
        .inertia(json!({ "password": "wrong" }))
        .await
        .assert_redirect_back_with_errors(&["password"]);

    assert!(User::find(user.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_only_owner_cannot_delete_their_account(app: Application) -> laravel::Result<()> {
    let (_, owner) = organization_with(Role::Owner).await?;

    app.delete("/profile")
        .acting_as(&owner)
        .from("/profile")
        .inertia(json!({ "password": "password" }))
        .await
        .assert_redirect_back_with_errors(&["account"]);

    app.delete("/profile")
        .acting_as(&owner)
        .from("/profile")
        .inertia(json!({ "password": "wrong" }))
        .await
        .assert_redirect_back_with_errors(&["password"]);

    assert!(User::find(owner.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn deleting_the_account_leaves_organizations_and_unassigns_tasks(app: Application) -> laravel::Result<()> {
    let (organization, owner) = organization_with(Role::Owner).await?;
    let member = member_of(&organization, Role::Owner).await?;
    let (project, columns) = project_with_board(&organization).await?;
    let assigned = task_in(&project, &columns[0]).await?;
    let reported = create!(Task::factory() {
        project: &project,
        column: &columns[0],
        position: 1,
        reporter: &member,
    })
    .await?;

    laravel::model::update!(Task::query().filter(Task::id.eq(assigned.id)) { assignee_id: member.id }).await?;
    create!(ProjectMember {
        project: &project,
        user: &member
    })
    .await?;

    app.delete("/profile")
        .acting_as(&member)
        .inertia(json!({ "password": "password" }))
        .await
        .assert_redirect_to("/login")
        .assert_session_has("success", "Your account has been deleted.")
        .assert_guest();

    assert!(User::find(member.id).await?.is_none());
    assert_eq!(organization.memberships().count().await?, 1);
    assert_eq!(Membership::role_in(organization.id, &owner).await?, Some(Role::Owner));
    assert_eq!(project.project_members().count().await?, 0);
    assert_eq!(Task::find_or_fail(assigned.id).await?.assignee_id, None);
    assert_eq!(Task::find_or_fail(reported.id).await?.reporter_id, None);

    app.get(format!("/tasks/{}", reported.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("task.reporter", json!(null));

    Ok(())
}
