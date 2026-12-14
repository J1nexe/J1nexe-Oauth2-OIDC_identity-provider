use laravel::prelude::*;
use crate::http::handlers::auth;
// use serde_json::json;

pub fn routes(route: &mut Router) {
    route.post("/v1/auth", auth::auth);
}