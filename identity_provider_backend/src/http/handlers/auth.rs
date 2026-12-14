use laravel::http::{IntoResponse, Response};
use laravel::prelude::*;
use serde_json::{Value, json};
use crate::jobs::authentication_worker::auth_worker;

pub async fn auth(req: Request) -> laravel::Result<Response> {
    println!("Method: {:?}", req.method());
    println!("Path: {}", req.path());
    println!("Headers: {:#?}", req.headers());

    if let Ok(Value::Object(payload)) = req.parse::<Value>() {
        match payload.get("type").and_then(|j| j.as_str()) {
            Some("login") => {
                let username = payload.get("username").and_then(|j| j.as_str());
                let password = payload.get("password").and_then(|j| j.as_str());

                auth_worker(username.unwrap().to_string(), password.unwrap().to_string());

                
                Ok(Json(json!({ "status": "ok" })).into_response())
            }
            _ => {
                println!("Invalid request");
                Ok(Json(json!({ "status": "error" })).with_status(400))
            }
        }
    } else {
        println!("Not a JSON payload");
        Ok(Json(json!({ "status": "error" })).with_status(400))
    }
}