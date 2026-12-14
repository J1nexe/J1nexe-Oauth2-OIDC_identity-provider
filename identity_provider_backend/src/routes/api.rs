use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route:get(/v1/auth, auth::auth);
}