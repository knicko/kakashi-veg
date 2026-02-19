mod nav;
pub mod narratives;
pub mod telegram;
mod ai_bar;

use crate::bridge::{BackendEvent, Bridge, TelegramMessage};
use crate::state::{AppState, VegPage, KeywordMatch};

pub struct VegApp {
    bridge: Bridge,
    state: AppState,
}

impl VegApp {
    pub fn new(bridge: Bridge, _egui_ctx: egui::Context) -> Self {
        let mut state = AppState::default();

        // Load existing Telegram config if present
        let config_path = std::path::Path::new("scrapers/telegram_scraper/config.json");
        if config_path.exists() {
            if let Ok(data) = std::fs::read_to_string(config_path) {
                if let Ok(cfg) = serde_json::from_str::<serde_json::Value>(&data) {
                    if let Some(id) = cfg.get("api_id").and_then(|v| v.as_u64()) {
                        state.tg_api_id = id.to_string();
                    }
                    if let Some(hash) = cfg.get("api_hash").and_then(|v| v.as_str()) {
                        state.tg_api_hash = hash.to_string();
                    }
                    if let Some(phone) = cfg.get("phone").and_then(|v| v.as_str()) {
                        state.tg_phone = phone.to_string();
                    }
                    if let Some(chats) = cfg.get("monitor_chats").and_then(|v| v.as_array()) {
                        state.tg_channels = chats.iter()
                            .filter_map(|v| v.as_str().map(|s| s.to_string()))
                            .collect();
                    }
                }
            }
        }

        Self { bridge, state }
    }

    fn process_events(&mut self) {
        let events = self.bridge.poll_events();
        for event in events {
            match event {
                BackendEvent::FeedItemReceived(item) => {
                    self.state.feed_item_count += 1;
                    self.state.feed_items.push_front(item);
                    while self.state.feed_items.len() > 200 {
                        self.state.feed_items.pop_back();
                    }
                }
                BackendEvent::TelegramMessageReceived(msg) => {
                    self.check_keyword_match(&msg);

                    self.state.telegram_messages.push_front(msg);
                    while self.state.telegram_messages.len() > 500 {
                        self.state.telegram_messages.pop_back();
                    }
                }
                BackendEvent::NarrativeDataUpdated {
                    narratives, alerts, briefings, signals, data_points, outcomes,
                } => {
                    self.state.narratives = narratives;
                    self.state.narrative_alerts = alerts;
                    self.state.narrative_briefings = briefings;
                    self.state.narrative_signals = signals;
                    self.state.narrative_data_points = data_points;
                    self.state.narrative_outcomes = outcomes;
                    self.state.narrative_db_connected = true;
                }
                BackendEvent::ScraperLog(line) => {
                    self.state.tg_scraper_running = true;
                    self.state.tg_scraper_log.push_back(line);
                    while self.state.tg_scraper_log.len() > 50 {
                        self.state.tg_scraper_log.pop_front();
                    }
                }
                BackendEvent::ScraperExited(reason) => {
                    self.state.tg_scraper_running = false;
                    self.state.tg_scraper_exit_msg = Some(reason);
                }
                BackendEvent::Error(msg) => {
                    tracing::error!("Backend error: {}", msg);
                }
                BackendEvent::AiTokenReceived(text) => {
                    self.state.ai_streaming_buffer.push_str(&text);
                    self.state.ai_scroll_to_bottom = true;
                }
                BackendEvent::AiStreamDone => {
                    if !self.state.ai_streaming_buffer.is_empty() {
                        self.state.ai_messages.push(crate::state::AiMessage {
                            role: crate::state::AiRole::Assistant,
                            content: self.state.ai_streaming_buffer.clone(),
                        });
                        self.state.ai_streaming_buffer.clear();
                    }
                    self.state.ai_is_streaming = false;
                    self.state.ai_scroll_to_bottom = true;
                }
                BackendEvent::AiStreamError(err) => {
                    self.state.ai_error = Some(err);
                    self.state.ai_is_streaming = false;
                    self.state.ai_streaming_buffer.clear();
                }
            }
        }
    }

    fn check_keyword_match(&mut self, msg: &TelegramMessage) {
        let content_lower = msg.content.to_lowercase();
        for keyword in &self.state.watched_keywords {
            if content_lower.contains(&keyword.to_lowercase()) {
                let preview = if msg.content.len() > 100 {
                    format!("{}...", &msg.content[..100])
                } else {
                    msg.content.clone()
                };
                let km = KeywordMatch {
                    keyword: keyword.clone(),
                    source: "telegram".to_string(),
                    preview,
                    author: msg.author.clone(),
                    channel: msg.source_name.clone(),
                    timestamp: msg.timestamp.clone(),
                };
                self.state.keyword_matches.push_front(km);
                while self.state.keyword_matches.len() > 200 {
                    self.state.keyword_matches.pop_back();
                }
                if !matches!(self.state.active_page, VegPage::Telegram) {
                    self.state.unread_keyword_count += 1;
                }
            }
        }
    }
}

impl eframe::App for VegApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_events();

        ctx.request_repaint_after(std::time::Duration::from_millis(500));

        egui::TopBottomPanel::top("nav_bar").show(ctx, |ui| {
            nav::render_nav(ui, &mut self.state);
        });

        egui::TopBottomPanel::bottom("status_bar")
            .max_height(20.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let status_color = if self.state.is_connected {
                        egui::Color32::from_rgb(74, 158, 74)
                    } else {
                        egui::Color32::from_rgb(158, 74, 74)
                    };
                    ui.colored_label(
                        status_color,
                        if self.state.is_connected { "CONNECTED" } else { "DISCONNECTED" },
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!("TG: {} msgs", self.state.telegram_messages.len()))
                            .size(10.0)
                            .color(egui::Color32::from_rgb(68, 68, 68)),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!("MATCHES: {}", self.state.keyword_matches.len()))
                            .size(10.0)
                            .color(if self.state.keyword_matches.is_empty() {
                                egui::Color32::from_rgb(68, 68, 68)
                            } else {
                                egui::Color32::from_rgb(230, 150, 30)
                            }),
                    );
                    ui.separator();
                    let (scraper_text, scraper_color) = if self.state.tg_scraper_running {
                        ("SCRAPER: RUNNING", egui::Color32::from_rgb(74, 158, 74))
                    } else {
                        ("SCRAPER: OFF", egui::Color32::from_rgb(68, 68, 68))
                    };
                    ui.label(
                        egui::RichText::new(scraper_text).size(10.0).color(scraper_color),
                    );
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.state.active_page {
                VegPage::Narratives => narratives::render_narratives(ui, &mut self.state),
                VegPage::Telegram => telegram::render_telegram(ui, &mut self.state),
            }
        });

        if ctx.input(|i| i.key_pressed(egui::Key::K) && i.modifiers.command) {
            self.state.ai_bar_open = !self.state.ai_bar_open;
        }

        if self.state.ai_bar_open && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.state.ai_bar_open = false;
        }

        if self.state.ai_bar_open {
            ai_bar::render_ai_bar(ctx, &mut self.state, &self.bridge);
        }
    }
}
