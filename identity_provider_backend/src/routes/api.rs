use laravel::prelude::*;
use crate::http::handlers::auth;
use laravel::http::middleware::Throttle;
// use serde_json::json;

pub fn routes(route: &mut Router) {
    route.post("/v1/auth/register", auth::register).middleware(Throttle::per_minute(5).bucket("auth-register"));
    route.post("/v1/auth/login", auth::login).middleware(Throttle::per_minute(5).bucket("auth-login"));
}