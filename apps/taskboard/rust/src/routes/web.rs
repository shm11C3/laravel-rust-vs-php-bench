use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    column_positions, dashboard, invitation_acceptances, invitations, notification_reads, notifications, organizations,
    project_archives, projects, registrations, sessions, task_assignments, task_completions, task_labels, task_moves,
    task_watchers, tasks,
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
        resource!(organizations::automation_rules::{index, store, update, destroy}).shallow();
        resource!(organizations::webhooks::{index, store, update, destroy}).shallow();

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
        resource!(projects::activities::{index});
        resource!(projects::saved_filters::{index, store, destroy}).shallow();
        route.get("/projects/{project}/time-report", projects::time_reports::show);
        resource!(projects::exports::{store});

        resource!(projects::tasks::{index, create, store});
        resource!(tasks::{show, edit, update, destroy});
        route.post("/tasks/{task}/move", task_moves::store);
        route.put("/tasks/{task}/assignment", task_assignments::update);
        route.post("/tasks/{task}/completion", task_completions::store);
        route.delete("/tasks/{task}/completion", task_completions::destroy);
        route.put("/tasks/{task}/labels", task_labels::update);
        route.post("/tasks/{task}/watcher", task_watchers::store);
        route.delete("/tasks/{task}/watcher", task_watchers::destroy);
        resource!(tasks::subtasks::{store});
        resource!(tasks::checklist_items::{store, update, destroy}).shallow();
        resource!(tasks::comments::{store, update, destroy}).shallow();
        resource!(tasks::attachments::{store, show, destroy}).shallow();
        resource!(tasks::time_entries::{index, store, destroy}).shallow();

        route.get("/notifications", notifications::index);
        route.post("/notification-reads", notification_reads::store);
        route.delete("/notification-reads/{user_notification}", notification_reads::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
