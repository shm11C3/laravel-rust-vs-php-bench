use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::organizations;
use crate::models::{Invitation, Membership, User};

#[laravel::input]
#[validate(authenticated)]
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

    Ok(None)
}
