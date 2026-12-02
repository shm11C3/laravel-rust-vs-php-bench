use laravel::mail::Mailable;
use laravel::prelude::*;
use laravel::time::Timestamp;
use taskboard_core::models::{Invitation, Organization, Role, User};

use crate::handlers::invitations;

#[derive(Mailable)]
#[mail(subject = "You're invited to join {organization_name}", view = "mail.invitation")]
pub struct InvitationMail {
    pub organization_name: String,
    pub inviter_name: String,
    pub role: Role,
    pub accept_url: String,
    pub expires_at: Timestamp,
}

impl InvitationMail {
    pub fn new(invitation: &Invitation, organization: &Organization, inviter: &User) -> laravel::Result<Self> {
        Ok(Self {
            organization_name: organization.name.clone(),
            inviter_name: inviter.name.clone(),
            role: invitation.role,
            accept_url: route!(invitations::show, invitation)?,
            expires_at: invitation.expires_at,
        })
    }
}
