// ======================================
// L402 Payment-Required Handlers
// ======================================
//
// L402 Protocol: HTTP 402 Payment Required
// - Client requests protected resource
// - Server returns 402 + invoice details
// - Client pays invoice via Lightning
// - Client retries request with payment proof
// - Server grants access

use crate::error::ApiError;
use crate::models::{L402ErrorBody, ProtectedResponse};
use crate::state::AppState;
use axum::{
    extract::{Path, Query, State},
    Json,
};
use std::collections::HashMap;

/// GET /protected?payment_hash=<hash>
///
/// L402 Flow:
/// 1. No payment_hash → create new invoice, return 402
/// 2. Has payment_hash but not paid → return 402 (reuse invoice)
/// 3. Has payment_hash and paid → return 200 + resource
pub async fn protected_route(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<ProtectedResponse>, ApiError> {
    let amount_msat = std::env::var("L402_PRICE_MSAT")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1000);
    let description = Some("Protected resource access");

    if let Some(payment_hash) = params.get("payment_hash") {
        // Check if payment has been received
        if state.lightning.is_payment_received(payment_hash) {
            // Payment received → grant access
            return Ok(Json(ProtectedResponse {
                message: "You have access to the protected resource ✅".to_string(),
            }));
        } else {
            // Payment not received → return 402 (reuse invoice)
            let invoice = state
                .lightning
                .get_invoice(payment_hash)
                .ok_or(ApiError::NotFound("Invoice not found"))?;

            let body = L402ErrorBody {
                message: "Payment Required: invoice exists but is not yet paid".to_string(),
                invoice_id: invoice.id.to_string(),
                payment_hash: payment_hash.clone(),
                amount_msat: invoice.amount_msat,
                currency: invoice.currency.clone(),
                invoice: invoice.bolt11.clone(),
            };
            return Err(ApiError::PaymentRequired(body));
        }
    }

    // No payment_hash → create new invoice
    let invoice = state
        .lightning
        .create_invoice(amount_msat, description)
        .map_err(|e| {
            let msg = format!("Failed to create invoice: {}", e);
            ApiError::Internal(Box::leak(msg.into_boxed_str()))
        })?;

    let body = L402ErrorBody {
        message: "Payment Required: please pay this invoice to access the resource".to_string(),
        invoice_id: invoice.id.to_string(),
        payment_hash: invoice.payment_hash.clone(),
        amount_msat: invoice.amount_msat,
        currency: invoice.currency.clone(),
        invoice: invoice.bolt11.clone(),
    };

    Err(ApiError::PaymentRequired(body))
}

/// POST /pay-invoice/{payment_hash}
///
/// Dev helper to mark an invoice as paid without a second Lightning node.
/// Real deployments should rely on LDK payment events instead.
pub async fn pay_invoice(
    State(state): State<AppState>,
    Path(payment_hash): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    state
        .lightning
        .mark_invoice_paid(&payment_hash)
        .map_err(|e| {
            let msg = format!("Invoice not found: {}", e);
            ApiError::NotFound(Box::leak(msg.into_boxed_str()))
        })?;

    Ok(Json(serde_json::json!({
        "status": "paid",
        "payment_hash": payment_hash
    })))
}
