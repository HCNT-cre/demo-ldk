// ======================================
// Main Entry Point
// ======================================

mod api;
mod error;
mod lightning;
mod models;
mod state;

mod bitcoin_client;

use axum::Router;
use lightning::LightningEngine;
use state::AppState;
use std::sync::Arc;
use tokio::net::TcpListener;

use lightning::ldk::LdkLightningEngine;

#[cfg(not(feature = "ldk"))]
compile_error!("LDK feature is required. Build with `--features ldk` or enable it by default.");

#[tokio::main]
async fn main() {
    // Initialize Lightning engine (LDK only)
    let lightning: Arc<dyn LightningEngine> =
        Arc::new(LdkLightningEngine::new().expect("Failed to initialize LDK engine"));

    let state = AppState::new(lightning);

    println!("🚀 Using LDK Lightning Engine");

    // Setup routes
    let app = Router::new()
        .route("/", axum::routing::get(api::hello))
        .route(
            "/users",
            axum::routing::post(api::create_user).get(api::list_users),
        )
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

    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse()
        .expect("PORT must be a valid number");

    let addr: std::net::SocketAddr = format!("{}:{}", host, port)
        .parse()
        .expect("Invalid address");
    println!("✅ Server running at http://{}", addr);
    println!("📝 L402 endpoints:");
    println!("   GET  /protected?payment_hash=<hash> - Access protected resource");
    println!("   POST /pay-invoice/{{payment_hash}}     - Dev-only invoice settlement toggle");

    let listener = TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}
