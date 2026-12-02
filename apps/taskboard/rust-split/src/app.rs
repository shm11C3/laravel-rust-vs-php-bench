use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use taskboard_account::AccountServiceProvider;
use taskboard_api::ApiServiceProvider;
use taskboard_core::models::User;
use taskboard_listeners::ListenersServiceProvider;
use taskboard_organizations::OrganizationsServiceProvider;
use taskboard_projects::ProjectsServiceProvider;
use taskboard_tasks::TasksServiceProvider;

use crate::http::middleware::HandleInertiaRequests;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(AccountServiceProvider);
            providers.add(OrganizationsServiceProvider);
            providers.add(ProjectsServiceProvider);
            providers.add(TasksServiceProvider);
            providers.add(ApiServiceProvider);
            providers.add(ListenersServiceProvider);
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
            // The login, home, password reset, and email verification pages live in another crate...
            auth.discover("taskboard_account");
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

#[must_use]
pub fn create() -> Application {
    configure().create()
}
