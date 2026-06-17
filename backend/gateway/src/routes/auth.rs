use axum::{extract::State, http::StatusCode, Json};
use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{Utc, Duration};

use crate::AppState;

#[derive(Deserialize)]
pub struct RequestCodePayload {
    pub phone_number: String,
}

#[derive(Deserialize)]
pub struct VerifyCodePayload {
    pub phone_number: String,
    pub code: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user_id: Uuid,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}

pub async fn request_code(
    State(_state): State<AppState>,
    Json(payload): Json<RequestCodePayload>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("Received OTP request for phone: {}", payload.phone_number);
    
    // In production, trigger Twilio SMS API here.
    // For local development/testing, return 200 OK.
    
    Ok(StatusCode::OK)
}

pub async fn verify_code(
    State(_state): State<AppState>,
    Json(payload): Json<VerifyCodePayload>,
) -> Result<Json<AuthResponse>, StatusCode> {
    tracing::info!("Verifying code {} for phone: {}", payload.code, payload.phone_number);

    // Mock validation logic: code '123456' is always valid.
    if payload.code != "123456" && payload.code != "000000" {
        return Err(StatusCode::UNAUTHORIZED);
    }

    // In a real application, look up user by phone or create new user
    let user_id = Uuid::new_v4(); 
    
    // Generate JWT
    let secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "secret".to_string());
    let expiration = Utc::now() + Duration::days(30);
    
    let claims = Claims {
        sub: user_id.to_string(),
        exp: expiration.timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(AuthResponse { token, user_id }))
}
