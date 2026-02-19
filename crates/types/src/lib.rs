use serde::{Deserialize, Serialize};

// === Feed Types ===

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedConditions {
    pub min_amount: Option<f64>,
    pub max_amount: Option<f64>,
    pub min_market_cap: Option<f64>,
    pub max_market_cap: Option<f64>,
    pub min_wallet_age: Option<f64>,
    pub max_wallet_age: Option<f64>,
    pub min_dormant_time: Option<f64>,
    pub max_dormant_time: Option<f64>,
    pub funding_sources: Option<Vec<String>>,
    pub first_mention_only: Option<bool>,
    pub repeat_wallet_min_buys: Option<u32>,
    pub repeat_wallet_window_min: Option<u32>,
    pub repeat_wallet_min_total: Option<f64>,
    pub funding_include_other: Option<bool>,
    pub condition_numbers: Option<Vec<i32>>,
    pub wallet_group_id: Option<String>,
    pub contracts: Option<Vec<String>>,
}

impl Default for FeedConditions {
    fn default() -> Self {
        Self {
            min_amount: None,
            max_amount: None,
            min_market_cap: None,
            max_market_cap: None,
            min_wallet_age: None,
            max_wallet_age: None,
            min_dormant_time: None,
            max_dormant_time: None,
            funding_sources: None,
            first_mention_only: None,
            repeat_wallet_min_buys: None,
            repeat_wallet_window_min: None,
            repeat_wallet_min_total: None,
            funding_include_other: None,
            condition_numbers: None,
            wallet_group_id: None,
            contracts: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FeedSource {
    Freshies,
    Dormants,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserFeedConfig {
    pub id: String,
    pub name: String,
    pub color: String,
    pub source: FeedSource,
    pub conditions: FeedConditions,
    pub sound_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedItem {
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
    pub coin_age: Option<String>,
    pub condition_desc: Option<String>,
    pub chat_name: Option<String>,
    pub timestamp: String,
    pub is_first_mention: bool,
}

// === Page Types ===

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Page {
    Feeds,
    Trade,
    Wallets,
    Backtest,
    Narratives,
    HistoricalData,
    Docs,
}

impl Page {
    pub fn label(&self) -> &'static str {
        match self {
            Page::Feeds => "FEEDS",
            Page::Trade => "TRADE",
            Page::Wallets => "WALLETS",
            Page::Backtest => "BACKTEST",
            Page::Narratives => "NARRATIVES",
            Page::HistoricalData => "HISTORICAL DATA",
            Page::Docs => "DOCS",
        }
    }

    pub const ALL: [Page; 7] = [
        Page::Feeds,
        Page::Trade,
        Page::Wallets,
        Page::Backtest,
        Page::Narratives,
        Page::HistoricalData,
        Page::Docs,
    ];
}

// === Feed Page / Active Feed ===

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedPage {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ActiveFeed {
    pub config: UserFeedConfig,
    pub items: Vec<FeedItem>,
}

// === Trade Page Types ===

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum WorkspaceItemType { Chart, Holders, Activity }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceItem {
    pub id: String,
    pub item_type: WorkspaceItemType,
    pub contract: String,
    pub symbol: String,
    pub added_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradePage {
    pub id: String,
    pub name: String,
    pub layout: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHistoryEntry {
    pub id: String,
    pub contract: String,
    pub symbol: String,
    pub searched_at: String,
}

// === Token Holder Types ===

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenHolder {
    pub rank: i32,
    pub address: String,
    pub holding_pct: f64,
    pub sold: f64,
    pub remaining: f64,
    pub entry_price_usd: Option<f64>,
    pub current_pnl_pct: Option<f64>,
    pub tx_count: i32,
    pub last_activity: Option<String>,
    pub is_top10: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenHoldersData {
    pub contract: String,
    pub symbol: String,
    pub holders: Vec<TokenHolder>,
    pub status: String,
    pub loaded_count: i32,
    pub total_count: i32,
}

// === Token Activity Types ===

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TradeAction { Buy, Sell }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenActivityItem {
    pub id: String,
    pub wallet: String,
    pub action: TradeAction,
    pub amount_sol: f64,
    pub market_cap: Option<String>,
    pub condition: Option<i32>,
    pub condition_desc: Option<String>,
    pub holder_rank: Option<i32>,
    pub is_top10: bool,
    pub timestamp: String,
    pub ticker: Option<String>,
    #[serde(default)]
    pub feed_id: Option<String>,
    #[serde(default)]
    pub is_first_sell: bool,
    #[serde(default)]
    pub is_top_holder: bool,
    #[serde(default)]
    pub wallet_age: Option<String>,
    #[serde(default)]
    pub dormant_time: Option<String>,
    #[serde(default)]
    pub tx_link: Option<String>,
}

// === Wallet Types ===

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Wallet {
    pub id: String,
    pub address: String,
    pub label: String,
    pub notes: String,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletGroup {
    pub id: String,
    pub name: String,
    pub description: String,
    pub member_count: i64,
}

// === Backtest Types ===

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopMover {
    pub rank: i32,
    pub ticker: String,
    pub contract: String,
    pub initial_mc: String,
    pub peak_mc: String,
    pub multiplier: f64,
    pub time_to_peak: String,
    pub source: String,
    pub condition: i32,
    pub entry_count: i32,
    #[serde(default)]
    pub first_seen: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestSuggestion {
    pub name: String,
    pub description: String,
    pub reasoning: String,
    pub conditions: Vec<(String, String, String)>, // (field, operator, value)
    pub would_catch: Vec<String>,
    pub success_rate: f64,
    pub total_matches: u32,
    pub winners: u32,
}

// === Scrape Types ===

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenScrape {
    pub id: String,
    pub contract: String,
    pub token_symbol: String,
    pub status: String,
    pub wallet_count: i32,
    pub analyzed_count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrapedWallet {
    pub address: String,
    pub buy_volume_usd: f64,
    pub sell_volume_usd: f64,
    pub buy_count: i32,
    pub sell_count: i32,
}

// === Narrative Pipeline Types ===

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NarrativeSource {
    Telegram,
    Twitter,
    Mock,
}

impl NarrativeSource {
    pub fn label(&self) -> &'static str {
        match self {
            NarrativeSource::Telegram => "TG",
            NarrativeSource::Twitter => "X",
            NarrativeSource::Mock => "MOCK",
        }
    }
}

impl std::fmt::Display for NarrativeSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NarrativeSource::Telegram => write!(f, "telegram"),
            NarrativeSource::Twitter => write!(f, "twitter"),
            NarrativeSource::Mock => write!(f, "mock"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineNarrative {
    pub id: String,
    pub label: String,
    pub keywords: Vec<String>,
    pub score: f64,
    pub velocity: f64,
    pub volume: u32,
    pub sources: Vec<NarrativeSource>,
    pub first_seen: String,
    pub last_seen: String,
    pub sample_texts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineAlert {
    pub id: String,
    pub label: String,
    pub keywords: Vec<String>,
    pub breakout_at: String,
    pub trigger: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineBriefing {
    pub id: String,
    pub topic: String,
    pub trigger: String,
    pub briefing: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineAuthorSignal {
    pub author: String,
    pub source: NarrativeSource,
    pub topics_called_early: u32,
    pub total_topics: u32,
    pub avg_lead_hours: f64,
    pub hit_rate: f64,
    pub early_signal: f64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineDataPoint {
    pub id: String,
    pub text: String,
    pub source: NarrativeSource,
    pub author: String,
    pub channel: String,
    pub timestamp: String,
    pub url: Option<String>,
    pub likes: Option<u32>,
    pub retweets: Option<u32>,
    pub replies: Option<u32>,
    pub views: Option<u64>,
    pub followers: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineAlertOutcome {
    pub id: String,
    pub alert_topic: String,
    pub alert_trigger: String,
    pub keywords: Vec<String>,
    pub pipeline_first_seen: String,
    pub google_trends_spike: Option<String>,
    pub google_trends_peak: Option<u32>,
    pub price_move_time: Option<String>,
    pub price_move_pct: Option<f64>,
    pub price_ticker: Option<String>,
    pub lead_hours_google: Option<f64>,
    pub lead_hours_price: Option<f64>,
    pub validated: bool,
    pub created_at: String,
}

/// One bucket in a topic's time-series (hourly aggregation of data_points).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicTimeBucket {
    pub hour: String,
    pub epoch_secs: f64,
    pub count: u32,
}

/// Full time-series for a single topic, ready for chart rendering.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicTimeSeries {
    pub label: String,
    pub buckets: Vec<TopicTimeBucket>,
}

// === Tracker Types ===

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackerTrade {
    pub id: String,
    pub wallet: String,
    pub token_symbol: String,
    pub contract: String,
    pub market_cap: String,
    pub amount_sol: f64,
    pub action: TradeAction,
    pub timestamp: String,
}