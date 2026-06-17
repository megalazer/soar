use axum::{extract::State, http::StatusCode, Extension, Json};
use uuid::Uuid;
use chrono::Utc;

use crate::AppState;
use crate::middleware::auth::Claims;
use crate::models::TravelerProfile;

#[derive(serde::Deserialize)]
pub struct UpsertProfilePayload {
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: String,
    pub gender: String,
    pub passport_number: Option<String>,
    pub passport_expiry: Option<String>,
    pub passport_nationality: Option<String>,
    pub ktn: Option<String>,
}

pub async fn get_profile(
    State(_state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<TravelerProfile>, StatusCode> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::BAD_REQUEST)?;

    // Mock response: in reality query the Postgres database using Diesel
    let profile = TravelerProfile {
        id: Uuid::new_v4(),
        user_id,
        first_name: "John".to_string(),
        last_name: "Doe".to_string(),
        date_of_birth: "1990-01-01".to_string(),
        gender: "M".to_string(),
        passport_number: Some("A12345678".to_string()),
        passport_expiry: Some("2030-01-01".to_string()),
        passport_nationality: Some("US".to_string()),
        ktn: Some("123456789".to_string()),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    Ok(Json(profile))
}

pub async fn upsert_profile(
    State(_state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<UpsertProfilePayload>,
) -> Result<Json<TravelerProfile>, StatusCode> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::BAD_REQUEST)?;

    // Mock database update/insert
    let profile = TravelerProfile {
        id: Uuid::new_v4(),
        user_id,
        first_name: payload.first_name,
        last_name: payload.last_name,
        date_of_birth: payload.date_of_birth,
        gender: payload.gender,
        passport_number: payload.passport_number,
        passport_expiry: payload.passport_expiry,
        passport_nationality: payload.passport_nationality,
        ktn: payload.ktn,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    Ok(Json(profile))
}

pub async fn delete_account(
    State(_state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<StatusCode, StatusCode> {
    let _user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::BAD_REQUEST)?;

    // Mock deletion of user, profiles, airline credentials, and cookie jars
    tracing::info!("GDPR: deleting all data for user {}", claims.sub);

    Ok(StatusCode::NO_CONTENT)
}
