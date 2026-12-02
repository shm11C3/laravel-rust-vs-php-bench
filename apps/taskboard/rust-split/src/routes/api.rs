use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    // Unknown API URLs answer with JSON too, before any token is asked for...
    route.fallback(async || laravel::abort(404));
}
