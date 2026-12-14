use laravel::prelude::*;

use crate::http::handlers::{analyses, generated_cvs};

pub fn routes(route: &mut Router) {
    route.get("/", analyses::index);
    route.post("/analyses", analyses::store);
    route.get("/analyses/{analysis}", analyses::show);
    route.post("/analyses/{analysis}/cv", generated_cvs::store);

    route.fallback(async || laravel::abort(404));
}
