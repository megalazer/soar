use axum::{extract::State, http::StatusCode, Extension, Json};
use uuid::Uuid;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::middleware::auth::Claims;

#[derive(Deserialize)]
pub struct SearchFlightsPayload {
    pub origin: String,
    pub destination: String,
    pub departure_date: String,
    pub return_date: Option<String>,
    pub cabin_class: String,
    pub passengers: i32,
}

#[derive(Serialize)]
pub struct SearchInitiatedResponse {
    pub search_id: Uuid,
    pub status: String,
}

#[derive(Serialize)]
pub struct FlightResult {
    pub id: String,
    pub airline: String,
    pub flight_number: String,
    pub origin: String,
    pub destination: String,
    pub departure_time: String,
    pub arrival_time: String,
    pub price_cents: i64,
    pub miles_cost: Option<i32>,
    pub booking_path: String, // "airline_direct" | "gds"
    pub status_benefits: Vec<String>,
}

#[derive(Serialize)]
pub struct PollSearchResponse {
    pub search_id: Uuid,
    pub is_completed: bool,
    pub results: Vec<FlightResult>,
}

pub async fn initiate_search(
    State(_state): State<AppState>,
    Extension(claims): Extension<Claims>,
    Json(payload): Json<SearchFlightsPayload>,
) -> Result<Json<SearchInitiatedResponse>, StatusCode> {
    let _user_id = Uuid::parse_str(&claims.sub).map_err(|_| StatusCode::BAD_REQUEST)?;

    tracing::info!(
        "Initiating search from {} to {} on {} (passengers: {})",
        payload.origin,
        payload.destination,
        payload.departure_date,
        payload.passengers
    );

    // Generate search ID and trigger asynchronous agent/GDS search workflow
    let search_id = Uuid::new_v4();

    Ok(Json(SearchInitiatedResponse {
        search_id,
        status: "initiated".to_string(),
    }))
}

pub async fn poll_search_results(
    State(_state): State<AppState>,
    Extension(_claims): Extension<Claims>,
    Path(id): Path<Uuid>,
) -> Result<Json<PollSearchResponse>, StatusCode> {
    use axum::extract::Path;
    tracing::info!("Polling search results for {}", id);

    // Mock search results (merging Connected Airline direct booking + GDS fallback)
    let results = vec![
        FlightResult {
            id: "UA101-2026-06".to_string(),
            airline: "ua".to_string(),
            flight_number: "UA101".to_string(),
            origin: "JFK".to_string(),
            destination: "LAX".to_string(),
            departure_time: "2026-06-20T08:00:00Z".to_string(),
            arrival_time: "2026-06-20T11:30:00Z".to_string(),
            price_cents: 25000, // $250.00
            miles_cost: Some(15000), // United MileagePlus option available!
            booking_path: "airline_direct".to_string(),
            status_benefits: vec!["free_checked_bag".to_string(), "priority_boarding".to_string()],
        },
        FlightResult {
            id: "AA202-2026-06".to_string(),
            airline: "aa".to_string(),
            flight_number: "AA202".to_string(),
            origin: "JFK".to_string(),
            destination: "LAX".to_string(),
            departure_time: "2026-06-20T10:15:00Z".to_string(),
            arrival_time: "2026-06-20T13:45:00Z".to_string(),
            price_cents: 31000, // $310.00
            miles_cost: None,
            booking_path: "airline_direct".to_string(),
            status_benefits: vec!["priority_boarding".to_string()],
        },
        FlightResult {
            id: "B6303-2026-06".to_string(),
            airline: "b6".to_string(), // JetBlue (GDS fallback since user hasn't connected TrueBlue account)
            flight_number: "B6303".to_string(),
            origin: "JFK".to_string(),
            destination: "LAX".to_string(),
            departure_time: "2026-06-20T14:00:00Z".to_string(),
            arrival_time: "2026-06-20T17:30:00Z".to_string(),
            price_cents: 22000,
            miles_cost: None,
            booking_path: "gds".to_string(),
            status_benefits: vec![],
        }
    ];

    Ok(Json(PollSearchResponse {
        search_id: id,
        is_completed: true,
        results,
    }))
}
