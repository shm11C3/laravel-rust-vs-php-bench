use laravel::prelude::*;
use laravel::validation::invalid;
use taskboard_core::models::{Invitation, InvitationPolicy, Membership, Organization, User};
use taskboard_domain::actions;

use crate::handlers::organizations;

/// Only people who have verified their email address may join, checked before the input is.
#[laravel::input]
#[validate(authorize(InvitationPolicy::accept))]
pub struct Acceptance {
    #[validate(required)]
    token: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<Acceptance>,
) -> laravel::Result<Redirect> {
    let Some(invitation) = Invitation::first_where(Invitation::token.eq(&input.token)).await? else {
        invalid!(token => "This invitation is invalid.");
    };

    if let Some(problem) = refusal(&invitation, &user).await? {
        invalid!(token => problem);
    }

    let membership = actions::invitations::accept(invitation, &user).await?;

    Ok(redirect!(organizations::show, membership.organization_id).with("success", "Welcome to the organization."))
}

async fn refusal(invitation: &Invitation, user: &User) -> laravel::Result<Option<&'static str>> {
    if invitation.accepted_at.is_some() {
        return Ok(Some("This invitation has already been accepted."));
    }

    if !invitation.is_pending() {
        return Ok(Some("This invitation has expired."));
    }

    if !invitation.email.eq_ignore_ascii_case(&user.email) {
        return Ok(Some("This invitation was sent to a different email address."));
    }

    if Membership::role_in(invitation.organization_id, user).await?.is_some() {
        return Ok(Some("You're already a member of this organization."));
    }

    // The invitation already holds a seat, so accepting it doesn't take another one...
    let organization = Organization::find_or_fail(invitation.organization_id).await?;

    if !organization.has_room_for_member(Some(&invitation.email)).await? {
        return Ok(Some("This organization has no free seats on its plan."));
    }

    Ok(None)
}
