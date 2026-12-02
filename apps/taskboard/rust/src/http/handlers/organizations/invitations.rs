use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::mail::InvitationMail;
use crate::models::{Invitation, Membership, Organization, OrganizationPolicy, Role, User, UserRef};

#[laravel::input]
#[validate(authorize(OrganizationPolicy::manage, route("organization")))]
pub struct NewInvitation {
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, one_of("admin", "member", "guest"))]
    role: Role,
}

#[derive(Serialize)]
struct PendingInvitation {
    id: i64,
    email: String,
    role: Role,
    expires_at: Timestamp,
    inviter: UserRef,
}

pub async fn index(Authenticated(user): Authenticated<User>, organization: Organization) -> laravel::Result<Page> {
    user.authorize(OrganizationPolicy::manage, &organization).await?;

    let invitations: Vec<PendingInvitation> = organization
        .invitations()
        .filter(Invitation::accepted_at.is_null() & Invitation::expires_at.is_future())
        .with(Invitation::inviter)
        .order_by(Invitation::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|invitation| PendingInvitation {
            id: invitation.id,
            email: invitation.email.clone(),
            role: invitation.role,
            expires_at: invitation.expires_at,
            inviter: UserRef::from(&*invitation.inviter),
        })
        .collect();

    Ok(inertia::render(
        "Invitations/Index",
        props! { organization, invitations },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    organization: Organization,
    Valid(input): Valid<NewInvitation>,
) -> laravel::Result<Redirect> {
    if is_member(&organization, &input.email).await? {
        invalid!(email => "This person is already a member of the organization.");
    }

    let invitation = db::transaction(async |_| {
        organization
            .invitations()
            .filter(Invitation::accepted_at.is_null() & same_email(&input.email))
            .delete()
            .await?;

        create!(Invitation {
            organization: &organization,
            email: &input.email,
            role: input.role,
            token: Invitation::new_token(),
            inviter: &user,
            expires_at: laravel::now().plus(Invitation::VALID_FOR_DAYS.days()),
        })
        .await
    })
    .await?;

    mail::to(&invitation.email)
        .queue(InvitationMail::new(&invitation, &organization, &user)?)
        .await?;

    Ok(redirect!(index, &organization).with("success", "Invitation sent."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, invitation: Invitation) -> laravel::Result<Redirect> {
    let organization = Organization::find_or_fail(invitation.organization_id).await?;

    user.authorize(OrganizationPolicy::manage, &organization).await?;

    invitation.delete().await?;

    Ok(redirect!(index, &organization).with("success", "Invitation cancelled."))
}

async fn is_member(organization: &Organization, email: &str) -> laravel::Result<bool> {
    let users = User::query().filter(same_email(email)).select_column(User::id);

    organization
        .memberships()
        .filter(Membership::user_id.is_in(users))
        .exists()
        .await
}

fn same_email(email: &str) -> db::Condition {
    db::raw!("lower(email) = lower({email})").into()
}
