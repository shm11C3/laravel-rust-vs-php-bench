use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::models::{AutomationRule, Invitation, Membership, Organization, Project, User, Webhook};

/// An administrative change in an organization: who made it, from where, and what changed.
#[model]
pub struct AuditLog {
    pub id: i64,
    pub organization_id: i64,
    pub user_id: Option<i64>,
    pub action: String,
    pub subject_type: String,
    pub subject_id: i64,
    pub changes: serde_json::Value,
    pub ip_address: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

impl AuditLog {
    /// Every action the log records, in the order the audit log page offers them.
    pub const ACTIONS: [&str; 16] = [
        "organization.updated",
        "membership.role_changed",
        "membership.removed",
        "invitation.created",
        "invitation.revoked",
        "project.created",
        "project.deleted",
        "project.archived",
        "project.unarchived",
        "webhook.created",
        "webhook.updated",
        "webhook.deleted",
        "webhook.secret_rotated",
        "automation_rule.created",
        "automation_rule.updated",
        "automation_rule.deleted",
    ];

    /// Records `{subject type}.{event}`, such as `project.archived`, as done by the request's
    /// user from its IP address.
    pub async fn record<S: Audited>(
        request: &Request,
        subject: &S,
        event: &str,
        changes: impl Serialize,
    ) -> laravel::Result<AuditLog> {
        let user: Option<User> = request.user().await?;
        let (organization_id, subject_id) = subject.audit_key();

        create!(AuditLog {
            organization_id,
            user_id: user.map(|user| user.id),
            action: format!("{}.{event}", S::SUBJECT_TYPE),
            subject_type: S::SUBJECT_TYPE,
            subject_id,
            changes: serde_json::to_value(changes)?,
            ip_address: request.ip().to_string(),
        })
        .await
    }
}

/// A record whose administrative changes go in its organization's audit log.
pub trait Audited {
    /// The record's model name, which also starts its actions, such as `project`.
    const SUBJECT_TYPE: &'static str;

    /// The organization whose log records the change, and the record's ID.
    fn audit_key(&self) -> (i64, i64);
}

impl Audited for Organization {
    const SUBJECT_TYPE: &'static str = "organization";

    fn audit_key(&self) -> (i64, i64) {
        (self.id, self.id)
    }
}

impl Audited for Membership {
    const SUBJECT_TYPE: &'static str = "membership";

    fn audit_key(&self) -> (i64, i64) {
        (self.organization_id, self.id)
    }
}

impl Audited for Invitation {
    const SUBJECT_TYPE: &'static str = "invitation";

    fn audit_key(&self) -> (i64, i64) {
        (self.organization_id, self.id)
    }
}

impl Audited for Project {
    const SUBJECT_TYPE: &'static str = "project";

    fn audit_key(&self) -> (i64, i64) {
        (self.organization_id, self.id)
    }
}

impl Audited for Webhook {
    const SUBJECT_TYPE: &'static str = "webhook";

    fn audit_key(&self) -> (i64, i64) {
        (self.organization_id, self.id)
    }
}

impl Audited for AutomationRule {
    const SUBJECT_TYPE: &'static str = "automation_rule";

    fn audit_key(&self) -> (i64, i64) {
        (self.organization_id, self.id)
    }
}

#[factory(AuditLog)]
pub struct AuditLogFactory;

impl AuditLogFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AuditLog> {
        create!(AuditLog {
            organization: Organization::factory(),
            action: "project.created",
            subject_type: "project",
            subject_id: fake.number(1..=1_000_000_i64),
            changes: json!({ "key": "WEB", "name": "Website" }),
            ip_address: "127.0.0.1",
        })
    }
}
