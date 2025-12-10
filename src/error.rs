// ======================================
// Error Types
// ======================================

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use crate::models::L402ErrorBody;

#[derive(Debug)]
pub enum ApiError {
    NotFound(&'static str),
    PaymentRequired(L402ErrorBody),
    BadRequest(&'static str),
    Internal(&'static str), // Note: In production, use String or proper error type
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::NotFound(msg) => {
                let body = Json(serde_json::json!({ "error": msg }));
                (StatusCode::NOT_FOUND, body).into_response()
            }
            ApiError::PaymentRequired(body) => {
                // HTTP 402 + L402 JSON body (invoice, amount, currency)
                (StatusCode::PAYMENT_REQUIRED, Json(body)).into_response()
            }
            ApiError::BadRequest(msg) => {
                let body = Json(serde_json::json!({ "error": msg }));
                (StatusCode::BAD_REQUEST, body).into_response()
            }
            ApiError::Internal(msg) => {
                let body = Json(serde_json::json!({ "error": msg }));
                (StatusCode::INTERNAL_SERVER_ERROR, body).into_response()
            }
        }
    }
}

