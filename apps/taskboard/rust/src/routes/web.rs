use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    column_positions, dashboard, invitation_acceptances, invitations, organizations, project_archives, projects,
    registrations, sessions,
};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/dashboard");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/dashboard", dashboard::show);

        resource!(organizations);
        resource!(organizations::memberships::{index, update, destroy}).shallow();
        resource!(organizations::invitations::{index, store, destroy}).shallow();
        resource!(organizations::projects::{index, create, store});

        route.get("/invitations/{invitation:token}", invitations::show);
        route.post("/invitation-acceptances", invitation_acceptances::store);

        resource!(projects::{show, edit, update, destroy});
        route.post("/projects/{project}/archive", project_archives::store);
        route.delete("/projects/{project}/archive", project_archives::destroy);

        route.get("/projects/{project}/members", projects::members::index);
        route.post("/projects/{project}/members", projects::members::store);
        route.delete("/project-members/{project_member}", projects::members::destroy);

        resource!(projects::columns::{store, update, destroy}).shallow();
        route.put("/columns/{column}/position", column_positions::update);

        resource!(projects::labels::{index, store, update, destroy}).shallow();
    });

    route.fallback(async || laravel::abort(404));
}
