use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;
use taskboard_core::models::{
    AuditLog, AutomationRule, Invitation, Membership, Organization, Plan, Project, Role, User, Webhook,
};

use crate::support::{InertiaVisit, member_of, organization_with, outsider, project_in, project_with_board};

/// The organization's audit log, oldest first, as `(action, changes)`.
async fn logged(organization: &Organization) -> laravel::Result<Vec<(String, Value)>> {
    let logs = organization.audit_logs().order_by(AuditLog::id).get().await?;

    Ok(logs.into_iter().map(|log| (log.action, log.changes)).collect())
}

fn entry(action: &str, changes: Value) -> (String, Value) {
    (action.to_owned(), changes)
}

#[laravel::test]
async fn organization_updates_record_what_changed(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let url = format!("/organizations/{}", organization.id);

    app.put(&url)
        .acting_as(&admin)
        .inertia(json!({ "name": organization.name, "plan": "free" }))
        .await
        .assert_redirect_to(&url);
    app.put(&url)
        .acting_as(&admin)
        .inertia(json!({ "name": "Renamed", "plan": "team" }))
        .await
        .assert_redirect_to(&url);

    assert_eq!(
        logged(&organization).await?,
        vec![entry(
            "organization.updated",
            json!({ "name": [organization.name, "Renamed"], "plan": ["free", "team"] })
        )]
    );

    let log = organization.audit_logs().first_or_fail().await?;

    assert_eq!(log.user_id, Some(admin.id));
    assert_eq!(log.subject_type, "organization");
    assert_eq!(log.subject_id, organization.id);
    assert_eq!(log.ip_address.as_deref(), Some("127.0.0.1"));
    assert_eq!(Organization::find_or_fail(organization.id).await?.plan, Plan::Team);

    Ok(())
}

#[laravel::test]
async fn membership_changes_are_recorded(app: Application) -> laravel::Result<()> {
    let (organization, owner) = organization_with(Role::Owner).await?;
    let member = member_of(&organization, Role::Member).await?;
    let membership = Membership::query()
        .filter(Membership::user_id.eq(member.id))
        .first_or_fail()
        .await?;
    let url = format!("/memberships/{}", membership.id);

    app.put(&url)
        .acting_as(&owner)
        .inertia(json!({ "role": "member" }))
        .await
        .assert_redirect();
    app.put(&url)
        .acting_as(&owner)
        .inertia(json!({ "role": "admin" }))
        .await
        .assert_redirect();
    app.delete(&url).acting_as(&owner).await.assert_redirect();

    assert_eq!(
        logged(&organization).await?,
        vec![
            entry(
                "membership.role_changed",
                json!({ "role": ["member", "admin"], "user_id": member.id })
            ),
            entry("membership.removed", json!({ "user_id": member.id, "role": "admin" })),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn invitations_are_recorded_when_sent_and_revoked(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;

    app.post(format!("/organizations/{}/invitations", organization.id))
        .acting_as(&admin)
        .inertia(json!({ "email": "ada@example.com", "role": "guest" }))
        .await
        .assert_redirect();

    let invitation = Invitation::first_where(Invitation::email.eq("ada@example.com"))
        .await?
        .unwrap();

    app.delete(format!("/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let summary = json!({ "email": "ada@example.com", "role": "guest" });

    assert_eq!(
        logged(&organization).await?,
        vec![
            entry("invitation.created", summary.clone()),
            entry("invitation.revoked", summary)
        ]
    );

    Ok(())
}

#[laravel::test]
async fn project_lifecycles_are_recorded_once_per_change(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;

    app.post(format!("/organizations/{}/projects", organization.id))
        .acting_as(&admin)
        .inertia(json!({ "key": "web", "name": "Website", "visibility": "organization" }))
        .await
        .assert_redirect();

    let project = Project::first_where(Project::key.eq("WEB")).await?.unwrap();
    let archive = format!("/projects/{}/archive", project.id);

    for _ in 0..2 {
        app.post(&archive).acting_as(&admin).await.assert_redirect();
    }
    for _ in 0..2 {
        app.delete(&archive).acting_as(&admin).await.assert_redirect();
    }
    app.delete(format!("/projects/{}", project.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let summary = json!({ "key": "WEB", "name": "Website" });

    assert_eq!(
        logged(&organization).await?,
        ["created", "archived", "unarchived", "deleted"]
            .map(|event| entry(&format!("project.{event}"), summary.clone()))
            .to_vec()
    );

    Ok(())
}

#[laravel::test]
async fn webhook_changes_and_secret_rotations_are_recorded_apart(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let old = "https://old.example.com/hook";
    let new = "https://new.example.com/hook";

    app.post(format!("/organizations/{}/webhooks", organization.id))
        .acting_as(&admin)
        .inertia(json!({ "url": old, "events": ["task.created"] }))
        .await
        .assert_redirect();

    let webhook = Webhook::query().first_or_fail().await?;
    let url = format!("/webhooks/{}", webhook.id);

    app.put(&url)
        .acting_as(&admin)
        .inertia(json!({ "url": old, "events": ["task.created"] }))
        .await
        .assert_redirect();
    app.put(&url)
        .acting_as(&admin)
        .inertia(json!({ "url": old, "events": ["task.created", "task.moved"], "enabled": false }))
        .await
        .assert_redirect();
    app.put(&url)
        .acting_as(&admin)
        .inertia(
            json!({ "url": new, "events": ["task.created", "task.moved"], "enabled": false, "rotate_secret": true }),
        )
        .await
        .assert_redirect();
    app.delete(&url).acting_as(&admin).await.assert_redirect();

    assert_eq!(
        logged(&organization).await?,
        vec![
            entry("webhook.created", json!({ "url": old })),
            entry(
                "webhook.updated",
                json!({ "url": old, "events": [["task.created"], ["task.created", "task.moved"]], "enabled": [true, false] })
            ),
            entry("webhook.updated", json!({ "url": [old, new] })),
            entry("webhook.secret_rotated", json!({ "url": new })),
            entry("webhook.deleted", json!({ "url": new })),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn automation_rule_changes_are_recorded(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let (project, _) = project_with_board(&organization).await?;
    let mut body = json!({
        "project_id": project.id,
        "name": "Escalate",
        "trigger": "task_created",
        "conditions": [],
        "actions": [{ "type": "set_priority", "value": "urgent" }],
    });

    app.post(format!("/organizations/{}/automation-rules", organization.id))
        .acting_as(&admin)
        .inertia(body.clone())
        .await
        .assert_redirect();

    let rule = AutomationRule::query().first_or_fail().await?;
    let url = format!("/automation-rules/{}", rule.id);

    app.put(&url)
        .acting_as(&admin)
        .inertia(body.clone())
        .await
        .assert_redirect();
    body["name"] = json!("Escalate faster");
    body["enabled"] = json!(false);
    app.put(&url).acting_as(&admin).inertia(body).await.assert_redirect();
    app.delete(&url).acting_as(&admin).await.assert_redirect();

    assert_eq!(
        logged(&organization).await?,
        vec![
            entry("automation_rule.created", json!({ "name": "Escalate" })),
            entry(
                "automation_rule.updated",
                json!({ "name": ["Escalate", "Escalate faster"], "enabled": [true, false] })
            ),
            entry("automation_rule.deleted", json!({ "name": "Escalate faster" })),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn admins_page_through_the_log_newest_first(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let older = create!(AuditLog::factory() { organization: &organization, user_id: admin.id }).await?;
    let newer = create!(AuditLog::factory() { organization: &organization, action: "webhook.created", subject_type: "webhook" }).await?;
    AuditLog::factory().create().await?;

    app.get(format!("/organizations/{}/audit-logs", organization.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("AuditLogs/Index")
        .equals("organization.id", organization.id)
        .equals("logs.total", 2)
        .equals("logs.per_page", 30)
        .equals("logs.data.0.id", newer.id)
        .equals("logs.data.0.user", json!(null))
        .equals("logs.data.1.id", older.id)
        .equals("logs.data.1.user", json!({ "id": admin.id, "name": admin.name }))
        .equals("logs.data.1.changes", json!({ "key": "WEB", "name": "Website" }))
        .equals("logs.data.1.ip_address", "127.0.0.1")
        .equals("filters", json!({ "action": null, "user": null }))
        .has_count("actions", 16)
        .equals("actions.0", "organization.updated");

    Ok(())
}

#[laravel::test]
async fn the_log_filters_by_action_and_user(app: Application) -> laravel::Result<()> {
    let (organization, admin) = organization_with(Role::Admin).await?;
    let other = User::factory().create().await?;
    let mine = create!(AuditLog::factory() { organization: &organization, user_id: admin.id }).await?;
    create!(AuditLog::factory() { organization: &organization, user_id: other.id }).await?;
    create!(AuditLog::factory() { organization: &organization, user_id: admin.id, action: "webhook.created" }).await?;
    let base = format!("/organizations/{}/audit-logs", organization.id);

    app.get(format!("{base}?action=project.created&user={}", admin.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("logs.total", 1)
        .equals("logs.data.0.id", mine.id)
        .equals("filters", json!({ "action": "project.created", "user": admin.id }));

    app.get(format!("{base}?action=task.deleted&user=-{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("logs.total", 3)
        .equals("filters", json!({ "action": null, "user": null }));

    Ok(())
}

#[laravel::test]
async fn only_admins_read_the_log(app: Application) -> laravel::Result<()> {
    let (organization, member) = organization_with(Role::Member).await?;
    let url = format!("/organizations/{}/audit-logs", organization.id);

    app.get(&url).await.assert_redirect_to("/login");
    app.get(&url).acting_as(&member).await.assert_forbidden();
    app.get(&url).acting_as(&outsider().await?).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn leaving_by_deleting_an_account_is_not_audited(app: Application) -> laravel::Result<()> {
    let (organization, _) = organization_with(Role::Owner).await?;
    let member = member_of(&organization, Role::Member).await?;
    project_in(&organization).await?;

    app.delete("/profile")
        .acting_as(&member)
        .inertia(json!({ "password": "password" }))
        .await
        .assert_redirect_to("/login");

    assert_eq!(organization.audit_logs().count().await?, 0);

    Ok(())
}
