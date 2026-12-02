use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::http::rules::{NotAMember, RoomForMember};
use crate::mail::InvitationMail;
use crate::models::{Invitation, Organization, OrganizationPolicy, Role, User, UserRef};

#[laravel::input]
pub struct NewInvitation {
    #[validate(bail, required, email, max_length(255))]
    email: String,
    #[validate(required, one_of("admin", "member", "guest"))]
    role: Role,
}

impl ValidatesRequest for NewInvitation {
    /// The organization's admins only, checked before the input is.
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let user: User = request.user().await?.or_abort(401)?;
        let organization: Organization = request.model("organization").await?;

        user.authorize(OrganizationPolicy::manage, &organization).await?;

        Ok(true)
    }

    /// The invitee mustn't be a member yet, and the plan must have a seat for them.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let organization: Organization = request.model("organization").await?;

        Ok(rules
            .field(
                "email",
                [Rule::custom(NotAMember {
                    organization: organization.clone(),
                })],
            )
            .field("plan", [Rule::custom(RoomForMember { organization })]))
    }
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

fn same_email(email: &str) -> db::Condition {
    db::raw!("lower(email) = lower({email})").into()
}
