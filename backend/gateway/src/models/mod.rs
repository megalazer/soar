use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub phone_number: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TravelerProfile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: String, // YYYY-MM-DD
    pub gender: String,
    pub passport_number: Option<String>,
    pub passport_expiry: Option<String>,
    pub passport_nationality: Option<String>,
    pub ktn: Option<String>, // Known Traveler Number
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AirlineAccount {
    pub id: Uuid,
    pub user_id: Uuid,
    pub airline: String,      // 'aa', 'ua', 'dl', 'wn'
    pub username: String,
    pub encrypted_password: Vec<u8>, // AES-256-GCM encrypted
    pub ff_number: Option<String>,   // Frequent flyer number
    pub status_tier: Option<String>, // 'platinum', 'gold', etc.
    pub miles_balance: i32,
    pub status: String,       // 'active', '2fa_needed', 'expired'
    pub last_verified: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Booking {
    pub id: Uuid,
    pub user_id: Uuid,
    pub source: String,       // 'airline_direct', 'gds'
    pub airline: String,
    pub pnr: Option<String>,
    pub total_price_cents: i64,
    pub status: String,       // 'confirmed', 'pending', 'cancelled'
    pub departure_time: DateTime<Utc>,
    pub arrival_time: DateTime<Utc>,
    pub origin: String,
    pub destination: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
