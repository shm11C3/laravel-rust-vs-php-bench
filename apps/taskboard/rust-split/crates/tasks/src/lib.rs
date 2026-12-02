pub mod handlers;
pub mod jobs;
pub mod mail;

use laravel::auth::Authenticate;
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::handlers::{
    projects, task_assignments, task_completions, task_labels, task_moves, task_watchers, tasks, template_tasks,
};

/// Tasks with their sub-resources, and a project's task list, saved filters, exports, and imports.
pub struct TasksServiceProvider;

impl ServiceProvider for TasksServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.routing().web(routes);
    }
}

fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        resource!(projects::saved_filters::{index, store, destroy}).shallow();
        resource!(projects::exports::{store});
        resource!(projects::imports::{store});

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
    });
}
