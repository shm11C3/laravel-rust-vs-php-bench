use laravel::auth::EmailVerification;
use laravel::db;
use laravel::mail;
use laravel::model::update;
use taskboard_core::models::{Task, User};

use crate::actions::memberships;
use crate::mail::VerifyEmailMail;

/// Emails the user a signed link that confirms their address.
pub async fn send_verification_link(verification: &EmailVerification<User>, user: &User) -> laravel::Result<()> {
    let url = verification.url(user)?;

    mail::to(user).queue(VerifyEmailMail::new(user, url)).await
}

/// Deletes the account. The user leaves every organization and its private projects, and their
/// tasks become unassigned. The tasks they reported stay, without a reporter.
pub async fn delete(user: User) -> laravel::Result<()> {
    Box::pin(db::transaction(async |_| {
        for membership in user.memberships().get().await? {
            memberships::remove(membership).await?;
        }

        update!(Task::query().filter(Task::assignee_id.eq(user.id)) {
            assignee_id: None::<i64>
        })
        .await?;

        user.delete().await
    }))
    .await
}
