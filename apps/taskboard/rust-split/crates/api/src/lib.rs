pub mod handlers;
pub mod middleware;

use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::prelude::*;
use taskboard_core::models::Ability;

use crate::handlers::api;
use crate::middleware::{authenticate_token, require_ability, throttle_token};

/// The JSON API, version 1.
pub struct ApiServiceProvider;

impl ServiceProvider for ApiServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.routing().api(routes);
    }
}

/// The JSON API, under `/api`. A request is checked for its token (`401`), then counted against the
/// token's rate limit (`429`), then checked for the ability its route needs (`403`), before any
/// record is looked up.
fn routes(route: &mut Router) {
    route
        .prefix("/v1")
        .middleware((authenticate_token, throttle_token))
        .group(|route| {
            route.middleware(require_ability(Ability::Read)).group(|route| {
                route.get("/projects", api::projects::index);
                route.get("/projects/{project}", api::projects::show);
                route.get("/projects/{project}/tasks", api::projects::tasks::index);
                route.get("/tasks/{task}", api::tasks::show);
                route.get("/tasks/{task}/time-entries", api::tasks::time_entries::index);
            });

            route.middleware(require_ability(Ability::Write)).group(|route| {
                route.post("/projects/{project}/tasks", api::projects::tasks::store);
                route.patch("/tasks/{task}", api::tasks::update);
                route.delete("/tasks/{task}", api::tasks::destroy);
                route.post("/tasks/{task}/comments", api::tasks::comments::store);
                route.post("/tasks/{task}/time-entries", api::tasks::time_entries::store);
            });
        });
}
