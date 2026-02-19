use axum::{extract::{State, Path}, Json};
use kakashi_types::FeedItem;
use serde_json::{json, Value};
use crate::SharedServerState;

/// POST /api/feed/:feed_id — receive feed item from Python monitors
pub async fn post_feed_item(
    State(state): State<SharedServerState>,
    Path(feed_id): Path<String>,
    Json(mut item): Json<FeedItem>,
) -> Json<Value> {
    // Ensure feed_id is set from path
    item.feed_id = feed_id;

    // Insert into database
    {
        let db = state.db.lock().await;
        if let Err(e) = db.insert_feed_item(&item).await {
            tracing::error!("Failed to insert feed item: {}", e);
        }
    }

    // Broadcast to UI via channel
    let _ = state.feed_tx.send(item);

    Json(json!({ "success": true }))
}
