pub mod handlers;

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::prelude::*;

use crate::handlers::{
    api_tokens, dashboard, email_verifications, notification_reads, notifications, password_reset_links,
    password_resets, profile, registrations, sessions, verification_notifications,
};

/// Signing in and out, registration, password resets, email verification, the profile, the
/// dashboard, notifications, and API tokens.
pub struct AccountServiceProvider;

impl ServiceProvider for AccountServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.routing().web(routes);
    }
}

fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
        route.get("/forgot-password", password_reset_links::create);
        route.post("/forgot-password", password_reset_links::store);
        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/dashboard", dashboard::show);

        route.get("/profile", profile::edit);
        route.put("/profile", profile::update);
        route.delete("/profile", profile::destroy);
        route.put("/profile/password", profile::password::update);
        route.post("/email/verification-notification", verification_notifications::store);
        route.get("/email/verify/{id}/{hash}", email_verifications::show);

        route.get("/notifications", notifications::index);
        route.post("/notification-reads", notification_reads::store);
        route.delete("/notification-reads/{user_notification}", notification_reads::destroy);

        route.get("/settings/tokens", api_tokens::index);
        route.post("/settings/tokens", api_tokens::store);
        route.delete("/settings/tokens/{api_token}", api_tokens::destroy);
    });
}
