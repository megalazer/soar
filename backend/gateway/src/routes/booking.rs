use axum::{extract::{Path, State}, http::{header, StatusCode}, Extension, Json, response::IntoResponse};
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use chrono::Utc;

use crate::AppState;
use crate::middleware::auth::Claims;
use crate::models::Booking;

#[derive(Deserialize)]
pub struct BookFlightPayload {
    pub flight_id: String,
    pub payment_method_id: String,
    pub use_miles: bool,
}

#[derive(Serialize)]
pub struct BookingInitiatedResponse {
    pub booking_id: Uuid,
    pub status: String,
}

#[derive(Serialize)]
pub struct BookingStatusResponse {
    pub booking_id: Uuid,
    pub status: String, // "initiated" | "authenticating" | "confirming" | "succeeded" | "failed"
    pub progress_percentage: String,
    pub status_message: String,
    pub pnr: Option<String>,
}

pub async fn initiate_booking(
    State(_state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<BookFlightPayload>,
) -> Result<Json<BookingInitiatedResponse>, StatusCode> {
    let _user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::BAD_REQUEST)?;

    tracing::info!(
        "Initiating booking for flight {} (use miles: {})",
        payload.flight_id,
        payload.use_miles
    );

    // Generate booking ID and spawn Temporal workflow
    let booking_id = Uuid::new_v4();

    Ok(Json(BookingInitiatedResponse {
        booking_id,
        status: "initiated".to_string(),
    }))
}

pub async fn poll_booking_status(
    State(_state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<BookingStatusResponse>, StatusCode> {
    tracing::info!("Polling booking status for {}", id);

    // Mock response demonstrating agent steps
    Ok(Json(BookingStatusResponse {
        booking_id: id,
        status: "succeeded".to_string(),
        progress_percentage: "100".to_string(),
        status_message: "Booking confirmed directly with United Airlines".to_string(),
        pnr: Some("UAXYZ123".to_string()),
    }))
}

pub async fn list_bookings(
    State(_state): State<AppState>,
    Extension(claims): Extension<Claims>,
) -> Result<Json<Vec<Booking>>, StatusCode> {
    let user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::BAD_REQUEST)?;

    let bookings = vec![
        Booking {
            id: Uuid::new_v4(),
            user_id,
            source: "airline_direct".to_string(),
            airline: "ua".to_string(),
            pnr: Some("UAXYZ123".to_string()),
            total_price_cents: 0, // Booked with 15k miles
            status: "confirmed".to_string(),
            departure_time: Utc::now() + chrono::Duration::days(3),
            arrival_time: Utc::now() + chrono::Duration::days(3) + chrono::Duration::hours(5),
            origin: "JFK".to_string(),
            destination: "LAX".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    ];

    Ok(Json(bookings))
}

pub async fn get_boarding_pass_qr(
    State(_state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    tracing::info!("Generating boarding pass QR for booking {}", id);

    // In a real app, generate pkpass / barcode bytes
    let mock_qr_png_bytes = vec![0u8; 100]; // Mock PNG file

    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CONTENT_DISPOSITION, "inline; filename=\"boarding_pass_qr.png\""),
        ],
        mock_qr_png_bytes,
    )
}
