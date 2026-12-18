use laravel::http::{IntoResponse, Json, Response};
use serde_json::json;
use crate::jobs::authentication_worker::RegisterUserJob;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce, aead::Aead};

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput{
    #[validate(required, max_length(255), unique(User::username))]
    pub username: String,
    #[validate(required, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: String,
}

pub async fn register(encrypted_payload: String) -> laravel::Result<Response> {
    let input = decrypt(&encrypted_payload).map_err(laravel::Error::msg)?;

    laravel::queue::dispatch(RegisterUserJob {
        username: input.username,
        password: input.password,
        email: input.email,
    }).await;
    Ok(Json(json!({ "status": "registration_queued" })).into_response())
}

pub async fn login() -> laravel::Result<Response> {
    Ok(Json(json!({ "status": "not_implemented" })).into_response())
}

fn decrypt(payload: &String) -> Result<RegisterInput, String> {
    let combined = STANDARD.decode(payload).map_err(|e| format!("Base64 decode failed: {}", e))?;
    if combined.len() < 12 {
        return Err("Payload too short".into());
    }
    let (nonce_bytes, cyphertext) = combined.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);
    let key_b64 = std::env::var("AES_DECRYPTION_KEY").map_err(|_| "AES_DECRYPTION_KEY not set".to_string())?;
    let key_bytes = STANDARD.decode(&key_b64).map_err(|e| format!("Key base64 decode failed: {}", e))?;
    if key_bytes.len() != 32 {
        return Err(format!("Key must be 32 bytes, got {}", key_bytes.len()));
    }
    let key = aes_gcm::Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cypher = Aes256Gcm::new(key);
    let plaintext = cypher.decrypt(nonce, cyphertext)
        .map_err(|_| "Decryption failed".to_string())?;
    let input: RegisterInput = serde_json::from_slice(&plaintext)
        .map_err(|e| format!("JSON parse failed: {}", e))?;

    Ok(input)
}