pub mod handlers;
pub mod mail;

use laravel::auth::Authenticate;
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::handlers::{invitation_acceptances, invitations, organizations};

/// Organizations with their members, invitations, automation rules, webhooks, search, audit log,
/// and reports.
pub struct OrganizationsServiceProvider;

impl ServiceProvider for OrganizationsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.routing().web(routes);
    }
}

fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        resource!(organizations);
        resource!(organizations::memberships::{index, update, destroy}).shallow();
        resource!(organizations::invitations::{index, store, destroy}).shallow();
        resource!(organizations::automation_rules::{index, store, update, destroy}).shallow();
        resource!(organizations::webhooks::{index, store, update, destroy}).shallow();
        route.get("/organizations/{organization}/search", organizations::search::index);
        route.get(
            "/organizations/{organization}/audit-logs",
            organizations::audit_logs::index,
        );
        route.get(
            "/organizations/{organization}/reports/workload",
            organizations::workload_reports::show,
        );
        route.get(
            "/organizations/{organization}/reports/cycle-time",
            organizations::cycle_time_reports::show,
        );

        route.get("/invitations/{invitation:token}", invitations::show);
        route.post("/invitation-acceptances", invitation_acceptances::store);
    });
}
