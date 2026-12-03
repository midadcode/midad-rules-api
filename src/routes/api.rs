use laravel::prelude::*;

use crate::http::rules;

pub fn routes(route: &mut Router) {
    route.get("/health", rules::health);
    route.get("/rules", rules::index);
    route.get("/rules/{id}", rules::show);
    route.fallback(async || laravel::abort(404));
}
