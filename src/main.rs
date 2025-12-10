// ======================================
// Main Entry Point
// ======================================

mod api;
mod error;
mod lightning;
mod models;
mod state;

use axum::Router;
use lightning::mock::MockLightningEngine;
use lightning::LightningEngine;
use state::AppState;
use std::{net::SocketAddr, sync::Arc};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // Initialize Lightning engine (mock for now, LDK in production)
    let lightning: Arc<dyn LightningEngine> = Arc::new(MockLightningEngine::new());
    let state = AppState::new(lightning);

    // Setup routes
    let app = Router::new()
        .route("/", axum::routing::get(api::hello))
        .route("/users", axum::routing::post(api::create_user).get(api::list_users))
        .route(
            "/users/{id}",
            axum::routing::get(api::get_user).delete(api::delete_user),
        )
        .route("/protected", axum::routing::get(api::protected_route))
        .route(
            "/pay-invoice/{payment_hash}",
            axum::routing::post(api::pay_invoice),
        )
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("✅ Server running at http://{}", addr);
    println!("📝 L402 endpoints:");
    println!("   GET  /protected?payment_hash=<hash> - Access protected resource");
    println!("   POST /pay-invoice/{{payment_hash}}     - Mark invoice as paid (mock)");

    let listener = TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}
