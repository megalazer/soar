use axum::{
    middleware::from_fn,
    routing::{delete, get, post},
    Router,
};

mod auth;
mod profile;
mod airline;
mod search;
mod booking;

use crate::AppState;

pub fn create_router(state: AppState) -> Router {
    // Public routes
    let public_routes = Router::new()
        .route("/auth/request-code", post(auth::request_code))
        .route("/auth/verify-code", post(auth::verify_code));

    // Protected routes (require JWT auth)
    let protected_routes = Router::new()
        .route("/profile", get(profile::get_profile).post(profile::upsert_profile))
        .route("/airline-accounts", post(airline::connect_account).get(airline::list_accounts))
        .route("/airline-accounts/:id", delete(airline::remove_account))
        .route("/airline-accounts/:id/refresh", post(airline::refresh_account))
        .route("/airline-accounts/:id/2fa", post(airline::submit_2fa))
        .route("/search", post(search::initiate_search))
        .route("/search/:id", get(search::poll_search_results))
        .route("/book", post(booking::initiate_booking))
        .route("/booking/:id", get(booking::poll_booking_status))
        .route("/bookings", get(booking::list_bookings))
        .route("/booking/:id/qr", get(booking::get_boarding_pass_qr))
        .route("/account", delete(profile::delete_account))
        .layer(from_fn(crate::middleware::auth_middleware));

    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .with_state(state)
}
