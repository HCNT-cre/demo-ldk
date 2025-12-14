// ======================================
// Data Models
// ======================================

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// User model
#[derive(Debug, Clone, Serialize)]
pub struct User {
    pub id: Uuid,
    pub name: String,
}

/// Request to create a new user
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub name: String,
}

/// Invoice model (mock Lightning invoice)
#[derive(Debug, Clone, Serialize)]
pub struct Invoice {
    pub id: Uuid,
    pub payment_hash: String, // SHA256 hash of preimage (BOLT11 standard)
    pub amount_msat: u64,     // Amount in millisatoshis
    pub currency: String,
    pub description: Option<String>,
    pub bolt11: Option<String>, // BOLT11 invoice string (if available)
    pub paid: bool,
    pub created_at: u64, // Unix timestamp
}

/// Response when access is allowed (after payment)
#[derive(Debug, Serialize)]
pub struct ProtectedResponse {
    pub message: String,
}

/// L402 error body (HTTP 402 Payment Required response)
#[derive(Debug, Serialize)]
pub struct L402ErrorBody {
    pub message: String,
    pub invoice_id: String,
    pub payment_hash: String, // For verification
    pub amount_msat: u64,
    pub currency: String,
    pub invoice: Option<String>, // BOLT11 invoice string (if available)
}
