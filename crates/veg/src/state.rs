use kakashi_types::{
    PipelineNarrative, PipelineAlert, PipelineBriefing,
    PipelineAuthorSignal, PipelineDataPoint, PipelineAlertOutcome,
    FeedItem,
};
use crate::bridge::TelegramMessage;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VegPage {
    Narratives,
    Telegram,
}

impl VegPage {
    pub fn label(&self) -> &'static str {
        match self {
            VegPage::Narratives => "NARRATIVES",
            VegPage::Telegram => "TELEGRAM",
        }
    }
    pub const ALL: [VegPage; 2] = [VegPage::Narratives, VegPage::Telegram];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NarrativeTab {
    Keywords,
    Alerts,
    Summary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiRole {
    User,
    Assistant,
}

#[derive(Debug, Clone)]
pub struct AiMessage {
    pub role: AiRole,
    pub content: String,
}

/// A keyword match hit
#[derive(Debug, Clone)]
pub struct KeywordMatch {
    pub keyword: String,
    pub source: String,
    pub preview: String,
    pub author: String,
    pub channel: String,
    pub timestamp: String,
}

pub struct AppState {
    pub active_page: VegPage,
    pub is_connected: bool,

    // Keyword Watchlist
    pub watched_keywords: Vec<String>,
    pub keyword_input: String,
    pub keyword_matches: VecDeque<KeywordMatch>,
    pub unread_keyword_count: u32,

    // Telegram
    pub telegram_messages: VecDeque<TelegramMessage>,
    pub telegram_filter: String,

    // Feed items (kept for AI context)
    pub feed_items: VecDeque<FeedItem>,
    pub feed_item_count: u64,

    // Narratives
    pub narrative_tab: NarrativeTab,
    pub narratives: Vec<PipelineNarrative>,
    pub narrative_alerts: Vec<PipelineAlert>,
    pub narrative_briefings: Vec<PipelineBriefing>,
    pub narrative_signals: Vec<PipelineAuthorSignal>,
    pub narrative_data_points: Vec<PipelineDataPoint>,
    pub narrative_outcomes: Vec<PipelineAlertOutcome>,
    pub narrative_db_connected: bool,
    pub alerts_panel_open: bool,
    pub selected_alert_label: Option<String>,
    pub raw_feed_filter: String,

    // Telegram Config
    pub tg_config_open: bool,
    pub tg_api_id: String,
    pub tg_api_hash: String,
    pub tg_phone: String,
    pub tg_channels_input: String,
    pub tg_channels: Vec<String>,
    pub tg_config_status: Option<String>,
    pub tg_scraper_running: bool,
    pub tg_scraper_log: VecDeque<String>,
    pub tg_scraper_exit_msg: Option<String>,

    // AI Command Bar
    pub ai_bar_open: bool,
    pub ai_input: String,
    pub ai_messages: Vec<AiMessage>,
    pub ai_streaming_buffer: String,
    pub ai_is_streaming: bool,
    pub ai_error: Option<String>,
    pub ai_scroll_to_bottom: bool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            active_page: VegPage::Narratives,
            is_connected: true,

            watched_keywords: Vec::new(),
            keyword_input: String::new(),
            keyword_matches: VecDeque::with_capacity(200),
            unread_keyword_count: 0,

            telegram_messages: VecDeque::with_capacity(500),
            telegram_filter: String::new(),

            feed_items: VecDeque::with_capacity(200),
            feed_item_count: 0,

            narrative_tab: NarrativeTab::Keywords,
            narratives: Vec::new(),
            narrative_alerts: Vec::new(),
            narrative_briefings: Vec::new(),
            narrative_signals: Vec::new(),
            narrative_data_points: Vec::new(),
            narrative_outcomes: Vec::new(),
            narrative_db_connected: false,
            alerts_panel_open: false,
            selected_alert_label: None,
            raw_feed_filter: String::new(),

            tg_config_open: false,
            tg_api_id: String::new(),
            tg_api_hash: String::new(),
            tg_phone: String::new(),
            tg_channels_input: String::new(),
            tg_channels: Vec::new(),
            tg_config_status: None,
            tg_scraper_running: false,
            tg_scraper_log: VecDeque::with_capacity(50),
            tg_scraper_exit_msg: None,

            ai_bar_open: false,
            ai_input: String::new(),
            ai_messages: Vec::new(),
            ai_streaming_buffer: String::new(),
            ai_is_streaming: false,
            ai_error: None,
            ai_scroll_to_bottom: false,
        }
    }
}
