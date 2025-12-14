// ======================================
// User Management Handlers
// ======================================

use crate::error::ApiError;
use crate::models::{CreateUserRequest, User};
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;

/// GET / - Hello endpoint
pub async fn hello() -> &'static str {
    "Hello from Axum + L402 mock!"
}

/// POST /users - Create a new user
pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<Json<User>, ApiError> {
    if payload.name.trim().is_empty() {
        return Err(ApiError::BadRequest("Name must not be empty"));
    }

    let mut users = state.users.lock().expect("users lock poisoned");

    let user = User {
        id: Uuid::new_v4(),
        name: payload.name,
    };

    users.insert(user.id, user.clone());

    Ok(Json(user))
}

/// GET /users - List all users
pub async fn list_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, ApiError> {
    let users = state.users.lock().expect("users lock poisoned");
    let all: Vec<User> = users.values().cloned().collect();
    Ok(Json(all))
}

/// GET /users/{id} - Get user by ID
pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<User>, ApiError> {
    let users = state.users.lock().expect("users lock poisoned");

    let parsed = Uuid::parse_str(&id).map_err(|_| ApiError::BadRequest("Invalid UUID format"))?;

    let user = users
        .get(&parsed)
        .cloned()
        .ok_or(ApiError::NotFound("User not found"))?;

    Ok(Json(user))
}

/// DELETE /users/{id} - Delete user by ID
pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut users = state.users.lock().expect("users lock poisoned");

    let parsed = Uuid::parse_str(&id).map_err(|_| ApiError::BadRequest("Invalid UUID format"))?;

    let removed = users.remove(&parsed);

    if removed.is_some() {
        Ok(Json(serde_json::json!({ "deleted": true })))
    } else {
        Err(ApiError::NotFound("User not found"))
    }
}
