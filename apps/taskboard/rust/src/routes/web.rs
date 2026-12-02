use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    api_tokens, column_positions, dashboard, email_verifications, invitation_acceptances, invitations,
    milestone_closures, notification_reads, notifications, organizations, password_reset_links, password_resets,
    profile, project_archives, projects, registrations, sessions, task_assignments, task_completions, task_labels,
    task_moves, task_watchers, tasks, template_tasks, verification_notifications,
};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/dashboard");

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

        resource!(organizations);
        resource!(organizations::memberships::{index, update, destroy}).shallow();
        resource!(organizations::invitations::{index, store, destroy}).shallow();
        resource!(organizations::projects::{index, create, store});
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
        resource!(projects::imports::{store});

        resource!(projects::milestones::{index, store, show, update, destroy}).shallow();
        route.post("/milestones/{milestone}/closure", milestone_closures::store);
        route.delete("/milestones/{milestone}/closure", milestone_closures::destroy);

        resource!(projects::custom_fields::{index, store, update, destroy}).shallow();

        resource!(projects::templates::{index, store});
        route.put("/templates/{task_template}", projects::templates::update);
        route.delete("/templates/{task_template}", projects::templates::destroy);
        route.post("/templates/{task_template}/tasks", template_tasks::store);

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
        route.post("/tasks/{task}/dependencies", tasks::dependencies::store);
        route.delete("/task-dependencies/{task_dependency}", tasks::dependencies::destroy);
        route.put("/tasks/{task}/custom-fields", tasks::custom_fields::update);

        route.get("/notifications", notifications::index);
        route.post("/notification-reads", notification_reads::store);
        route.delete("/notification-reads/{user_notification}", notification_reads::destroy);

        route.get("/settings/tokens", api_tokens::index);
        route.post("/settings/tokens", api_tokens::store);
        route.delete("/settings/tokens/{api_token}", api_tokens::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
