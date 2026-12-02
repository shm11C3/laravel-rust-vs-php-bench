use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use serde::Serialize;
use taskboard_core::models::{Invitation, Organization, Role};

#[derive(Serialize)]
struct InvitationDetails {
    email: String,
    role: Role,
    expires_at: Timestamp,
    organization: OrganizationRef,
}

#[derive(Serialize)]
struct OrganizationRef {
    id: i64,
    name: String,
}

/// Shows an invitation found by its token, so the link in the email is all a user needs.
pub async fn show(invitation: Invitation) -> laravel::Result<Page> {
    let organization = Organization::find_or_fail(invitation.organization_id).await?;

    let invitation = InvitationDetails {
        email: invitation.email,
        role: invitation.role,
        expires_at: invitation.expires_at,
        organization: OrganizationRef {
            id: organization.id,
            name: organization.name,
        },
    };

    Ok(inertia::render("Invitations/Show", props! { invitation }))
}
