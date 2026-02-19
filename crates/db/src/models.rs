// Database row models — these map directly to SQLite rows.
// Higher-level types live in kakashi-types.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedItemRow {
    pub id: String,
    pub feed_id: String,
    pub ticker: String,
    pub coin_name: Option<String>,
    pub amount: f64,
    pub market_cap: String,
    pub wallet: String,
    pub wallet_age: Option<String>,
    pub dormant_time: Option<String>,
    pub funding_source: Option<String>,
    pub contract: String,
    pub tx_link: Option<String>,
    pub condition: i32,
    pub timestamp: String,
    pub is_first_mention: bool,
    pub coin_age: Option<String>,
    pub condition_desc: Option<String>,
    pub chat_name: Option<String>,
}