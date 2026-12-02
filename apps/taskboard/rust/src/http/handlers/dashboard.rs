use laravel::inertia::{self, Page, props};
use serde_json::Value;

// The dashboard's lists are filled in once tasks and notifications land...
#[laravel::auth::page(home)]
pub async fn show() -> Page {
    let none: Vec<Value> = Vec::new();

    inertia::render(
        "Dashboard",
        props! {
            assigned => &none,
            overdue => &none,
            due_this_week => &none,
            notifications => &none,
            organizations => &none,
        },
    )
}
