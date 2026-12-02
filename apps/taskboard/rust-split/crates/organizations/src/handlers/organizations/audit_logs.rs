use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use taskboard_core::models::{AuditLog, Organization, OrganizationPolicy, User, UserRef};

const PER_PAGE: u64 = 30;

/// Unknown actions and user IDs that aren't digits are ignored, as the task list's filters are.
#[laravel::query]
pub struct AuditLogFilters {
    action: Option<String>,
    user: Option<String>,
}

#[derive(Serialize)]
struct AppliedFilters {
    action: Option<&'static str>,
    user: Option<i64>,
}

#[derive(Serialize)]
struct AuditLogEntry {
    id: i64,
    action: String,
    subject_type: String,
    subject_id: i64,
    changes: serde_json::Value,
    ip_address: Option<String>,
    created_at: Timestamp,
    user: Option<UserRef>,
}

impl AuditLogFilters {
    fn applied(&self) -> AppliedFilters {
        let action = self
            .action
            .as_deref()
            .and_then(|action| AuditLog::ACTIONS.into_iter().find(|&known| known == action));
        let user = self
            .user
            .as_deref()
            .filter(|user| user.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|user| user.parse().ok());

        AppliedFilters { action, user }
    }
}

/// The organization's administrative changes, newest first.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    organization: Organization,
    Query(filters): Query<AuditLogFilters>,
) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let filters = filters.applied();

    let logs = organization
        .audit_logs()
        .filter(filters.action.map(|action| AuditLog::action.eq(action)))
        .filter(filters.user.map(|user_id| AuditLog::user_id.eq(user_id)))
        .with(AuditLog::user)
        .order_by(AuditLog::created_at.desc())
        .order_by(AuditLog::id.desc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(|log| AuditLogEntry {
            user: log.user.as_ref().map(UserRef::from),
            id: log.id,
            action: log.action,
            subject_type: log.subject_type,
            subject_id: log.subject_id,
            changes: log.changes,
            ip_address: log.ip_address,
            created_at: log.created_at,
        });

    let actions = AuditLog::ACTIONS;

    Ok(inertia::render(
        "AuditLogs/Index",
        props! { organization, logs, filters, actions },
    ))
}
