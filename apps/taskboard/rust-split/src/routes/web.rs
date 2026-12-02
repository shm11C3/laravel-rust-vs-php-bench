use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.redirect("/", "/dashboard");

    route.fallback(async || laravel::abort(404));
}
