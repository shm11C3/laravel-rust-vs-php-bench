//! Listeners for the events in `taskboard_core::events`, with the due reminders job and the mail
//! they send, which link to task pages.
pub mod jobs;
pub mod listeners;
pub mod mail;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub struct ListenersServiceProvider;

impl ServiceProvider for ListenersServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.events().discover(env!("CARGO_CRATE_NAME"));
    }
}
