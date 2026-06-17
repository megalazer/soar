use axum::{extract::{Path, State}, http::StatusCode, Extension, Json};
use uuid::Uuid;
use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::middleware::auth::Claims;
use crate::models::AirlineAccount;

#[derive(Deserialize)]
pub struct ConnectAccountPayload {
    pub airline: String, // 'aa', 'ua', 'dl', 'wn'
    pub username: String,
    pub password: String,
    pub ff_number: Option<String>,
}

#[derive(Deserialize)]
pub struct Submit2faPayload {
    pub code: String,
}

#[derive(Serialize)]
pub struct ConnectionStatus {
    pub status: String,
    pub message: String,
}

pub async fn connect_account(
    State(_state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<ConnectAccountPayload>,
) -> Result<Json<AirlineAccount>, StatusCode> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::BAD_REQUEST)?;

    // Encrypt password (mock local encryption mimicking AWS KMS)
    let encrypted_password = format!("ENC_KMS_{}", payload.password).into_bytes();

    let account = AirlineAccount {
        id: Uuid::new_v4(),
        user_id,
        airline: payload.airline,
        username: payload.username,
        encrypted_password,
        ff_number: payload.ff_number,
        status_tier: Some("General Member".to_string()),
        miles_balance: 0,
        status: "active".to_string(),
        last_verified: Some(Utc::now()),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    Ok(Json(account))
}

pub async fn list_accounts(
    State(_state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<AirlineAccount>>, StatusCode> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::BAD_REQUEST)?;

    // Return a mock list of connected airline accounts
    let accounts = vec![
        AirlineAccount {
            id: Uuid::new_v4(),
            user_id,
            airline: "ua".to_string(),
            username: "united_traveler".to_string(),
            encrypted_password: b"mock_encrypted_pw".to_vec(),
            ff_number: Some("UA12345678".to_string()),
            status_tier: Some("Premier Gold".to_string()),
            miles_balance: 45000,
            status: "active".to_string(),
            last_verified: Some(Utc::now()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        },
        AirlineAccount {
            id: Uuid::new_v4(),
            user_id,
            airline: "aa".to_string(),
            username: "aa_frequent_flyer".to_string(),
            encrypted_password: b"mock_encrypted_pw".to_vec(),
            ff_number: Some("AA87654321".to_string()),
            status_tier: Some("Platinum Pro".to_string()),
            miles_balance: 85200,
            status: "2fa_needed".to_string(),
            last_verified: Some(Utc::now()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    ];

    Ok(Json(accounts))
}

pub async fn remove_account(
    State(_state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("Removing airline account {}", id);
    // Delete credentials & cookies
    Ok(StatusCode::NO_CONTENT)
}

pub async fn refresh_account(
    State(_state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<ConnectionStatus>, StatusCode> {
    tracing::info!("Triggering browser agent check for account {}", id);
    // Background worker checks auth & updates miles
    Ok(Json(ConnectionStatus {
        status: "refreshing".to_string(),
        message: "Triggered mileage and status refresh".to_string(),
    }))
}

pub async fn submit_2fa(
    State(_state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<Uuid>,
    Json(payload): Json<Submit2faPayload>,
) -> Result<Json<ConnectionStatus>, StatusCode> {
    tracing::info!("Submitting 2FA code {} for account {}", payload.code, id);
    // Forward 2FA to Temporal agent flow waiting for signal
    Ok(Json(ConnectionStatus {
        status: "authenticating".to_string(),
        message: "Verification code submitted to agent".to_string(),
    }))
}
