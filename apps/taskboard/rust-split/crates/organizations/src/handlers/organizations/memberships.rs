use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;
use serde_json::json;
use taskboard_core::models::{AuditLog, Membership, MembershipPolicy, Organization, OrganizationPolicy, Role, User};
use taskboard_domain::actions;

use crate::handlers::organizations;

#[laravel::input]
#[validate(authenticated)]
pub struct RoleChange {
    #[validate(required)]
    role: Role,
}

#[derive(Serialize)]
struct MembershipRow {
    id: i64,
    role: Role,
    user: Member,
    created_at: Timestamp,
}

#[derive(Serialize)]
struct Member {
    id: i64,
    name: String,
    email: String,
}

pub async fn index(Authenticated(user): Authenticated<User>, organization: Organization) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::view, &organization).await?;

    let memberships: Vec<MembershipRow> = organization
        .memberships()
        .with(Membership::user)
        .order_by(Membership::id)
        .get()
        .await?
        .into_iter()
        .map(|membership| MembershipRow {
            id: membership.id,
            role: membership.role,
            user: Member {
                id: membership.user.id,
                name: membership.user.name.clone(),
                email: membership.user.email.clone(),
            },
            created_at: membership.created_at,
        })
        .collect();

    let can_manage = user.can(OrganizationPolicy::manage, &organization).await?;

    Ok(inertia::render(
        "Memberships/Index",
        props! { organization, memberships, can_manage },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut membership: Membership,
    input: ValidRequest<RoleChange>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();

    user.authorize(MembershipPolicy::update, (&membership, &input.role))
        .await?;

    if is_last_owner(&membership).await? && input.role != Role::Owner {
        invalid!(role => "An organization needs at least one owner.");
    }

    let previous = membership.role;

    db::transaction(async |_| {
        update!(membership { role: input.role }).await?;

        if membership.role != previous {
            let changes = json!({ "role": [previous, membership.role], "user_id": membership.user_id });

            AuditLog::record(&request, &membership, "role_changed", changes).await?;
        }

        Ok(())
    })
    .await?;

    Ok(redirect!(index, membership.organization_id).with("success", "Role updated."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    membership: Membership,
    request: Request,
) -> laravel::Result<Redirect> {
    user.authorize(MembershipPolicy::delete, &membership).await?;

    if is_last_owner(&membership).await? {
        invalid!(membership => "The last owner can't leave the organization.");
    }

    let organization_id = membership.organization_id;
    let left = membership.user_id == user.id;

    Box::pin(db::transaction(async |_| {
        let changes = json!({ "user_id": membership.user_id, "role": membership.role });

        AuditLog::record(&request, &membership, "removed", changes).await?;

        actions::memberships::remove(membership).await
    }))
    .await?;

    if left {
        return Ok(redirect!(organizations::index).with("success", "You left the organization."));
    }

    Ok(redirect!(index, organization_id).with("success", "Member removed."))
}

async fn is_last_owner(membership: &Membership) -> laravel::Result<bool> {
    Ok(membership.role == Role::Owner && Membership::owners_count(membership.organization_id).await? == 1)
}
