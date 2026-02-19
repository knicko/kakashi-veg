pub mod auth;
pub mod routes;

use axum::{Router, routing::{get, post}, extract::State, Json};
use kakashi_db::Database;
use kakashi_types::FeedItem;
use std::sync::Arc;
use tokio::sync::{Mutex, broadcast};
use tower_http::cors::CorsLayer;

/// Shared server state passed to all axum handlers
pub struct ServerState {
    pub db: Mutex<Database>,
    pub feed_tx: broadcast::Sender<FeedItem>,
}

pub type SharedServerState = Arc<ServerState>;

/// Build the axum router with all endpoints
pub fn build_router(state: SharedServerState) -> Router {
    Router::new()
        .route("/health", get(routes::health::health_check))
        .route("/api/feed/{feed_id}", post(routes::feed::post_feed_item))
        .layer(CorsLayer::permissive())
        .with_state(state)
}
