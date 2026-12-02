pub mod handlers;

use laravel::auth::Authenticate;
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::handlers::{column_positions, milestone_closures, organizations, project_archives, projects};

/// Projects with their archive, members, columns, labels, activity, time report, milestones,
/// custom fields, and templates.
pub struct ProjectsServiceProvider;

impl ServiceProvider for ProjectsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.routing().web(routes);
    }
}

fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        resource!(organizations::projects::{index, create, store});

        resource!(projects::{show, edit, update, destroy});
        route.post("/projects/{project}/archive", project_archives::store);
        route.delete("/projects/{project}/archive", project_archives::destroy);

        route.get("/projects/{project}/members", projects::members::index);
        route.post("/projects/{project}/members", projects::members::store);
        route.delete("/project-members/{project_member}", projects::members::destroy);

        resource!(projects::columns::{store, update, destroy}).shallow();
        route.put("/columns/{column}/position", column_positions::update);

        resource!(projects::labels::{index, store, update, destroy}).shallow();
        resource!(projects::activities::{index});
        route.get("/projects/{project}/time-report", projects::time_reports::show);

        resource!(projects::milestones::{index, store, show, update, destroy}).shallow();
        route.post("/milestones/{milestone}/closure", milestone_closures::store);
        route.delete("/milestones/{milestone}/closure", milestone_closures::destroy);

        resource!(projects::custom_fields::{index, store, update, destroy}).shallow();

        resource!(projects::templates::{index, store});
        route.put("/templates/{task_template}", projects::templates::update);
        route.delete("/templates/{task_template}", projects::templates::destroy);
    });
}
