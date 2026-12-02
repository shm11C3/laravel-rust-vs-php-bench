use laravel::db;
use laravel::model::{create, update};
use taskboard_core::events::MemberJoined;
use taskboard_core::models::{Invitation, Membership, User};

/// Turns an invitation into a membership for `user`.
pub async fn accept(mut invitation: Invitation, user: &User) -> laravel::Result<Membership> {
    let membership = db::transaction(async |_| {
        let membership = create!(Membership {
            organization_id: invitation.organization_id,
            user,
            role: invitation.role,
        })
        .await?;

        update!(invitation {
            accepted_at: laravel::now()
        })
        .await?;

        Ok(membership)
    })
    .await?;

    MemberJoined {
        organization_id: membership.organization_id,
        user_id: membership.user_id,
        membership_id: membership.id,
    }
    .dispatch()
    .await?;

    Ok(membership)
}
