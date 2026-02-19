use crate::state::AppState;
use crate::bridge::TelegramMessage;

const TEXT: egui::Color32 = egui::Color32::from_rgb(176, 176, 176);
const DIM: egui::Color32 = egui::Color32::from_rgb(85, 85, 85);
const GREEN: egui::Color32 = egui::Color32::from_rgb(80, 200, 80);
const ORANGE: egui::Color32 = egui::Color32::from_rgb(230, 150, 30);
const RED: egui::Color32 = egui::Color32::from_rgb(220, 50, 50);
const BLUE: egui::Color32 = egui::Color32::from_rgb(80, 160, 230);
const BG_SECONDARY: egui::Color32 = egui::Color32::from_rgb(10, 10, 10);
const BORDER: egui::Color32 = egui::Color32::from_rgb(26, 26, 26);

pub fn render_telegram(ui: &mut egui::Ui, state: &mut AppState) {
    render_header(ui, state);

    if state.tg_config_open {
        render_config_panel(ui, state);
        return;
    }

    // Right panel: keyword matches
    if !state.keyword_matches.is_empty() || !state.watched_keywords.is_empty() {
        egui::SidePanel::right("keyword_matches_panel")
            .resizable(true)
            .default_width(400.0)
            .min_width(280.0)
            .show_inside(ui, |ui| {
                render_keyword_matches(ui, state);
            });
    }

    render_message_feed(ui, state);
}

fn render_header(ui: &mut egui::Ui, state: &mut AppState) {
    egui::Frame::none()
        .fill(BG_SECONDARY)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .inner_margin(egui::Margin::symmetric(16, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Telegram Monitor")
                        .size(12.0)
                        .color(TEXT)
                        .strong(),
                );

                ui.add_space(12.0);

                // Connect / Settings button
                let btn_label = if state.tg_config_open { "Close Settings" } else { "Connect Telegram" };
                let btn_color = if state.tg_config_open { DIM } else { BLUE };
                if ui.add(
                    egui::Button::new(egui::RichText::new(btn_label).size(10.0).color(btn_color))
                        .fill(egui::Color32::TRANSPARENT)
                        .stroke(egui::Stroke::new(1.0, btn_color))
                ).clicked() {
                    state.tg_config_open = !state.tg_config_open;
                }

                if !state.tg_config_open {
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Filter:").size(10.0).color(DIM));
                    ui.add(
                        egui::TextEdit::singleline(&mut state.telegram_filter)
                            .desired_width(200.0)
                            .hint_text("search messages...")
                    );
                    if !state.telegram_filter.is_empty() {
                        if ui.small_button("Clear").clicked() {
                            state.telegram_filter.clear();
                        }
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let msg_count = state.telegram_messages.len();
                    ui.label(
                        egui::RichText::new(format!("{} messages", msg_count))
                            .size(9.0)
                            .color(DIM),
                    );

                    if state.tg_scraper_running {
                        ui.label(egui::RichText::new("SCRAPER RUNNING").size(9.0).color(GREEN));
                    } else if msg_count == 0 {
                        ui.label(egui::RichText::new("WAITING").size(9.0).color(ORANGE));
                    } else {
                        ui.label(egui::RichText::new("LIVE").size(9.0).color(GREEN));
                    }
                });
            });
        });
}

// ── Telegram Config Panel ───────────────────────────────────────

fn render_config_panel(ui: &mut egui::Ui, state: &mut AppState) {
    ui.add_space(16.0);

    let panel_width = (ui.available_width() * 0.6).max(400.0).min(700.0);
    let offset = (ui.available_width() - panel_width) / 2.0;

    ui.horizontal(|ui| {
        ui.add_space(offset);
        ui.vertical(|ui| {
            ui.set_width(panel_width);

            egui::Frame::none()
                .fill(egui::Color32::from_rgb(8, 8, 8))
                .stroke(egui::Stroke::new(1.0, BORDER))
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("CONNECT YOUR TELEGRAM")
                            .size(14.0)
                            .color(TEXT)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Enter your Telegram API credentials to monitor channels in real-time.")
                            .size(10.0)
                            .color(DIM),
                    );
                    ui.add_space(4.0);

                    // Link to get API credentials
                    let link_resp = ui.add(
                        egui::Label::new(
                            egui::RichText::new("Get your API credentials at my.telegram.org")
                                .size(10.0)
                                .color(BLUE)
                        ).sense(egui::Sense::click())
                    );
                    if link_resp.clicked() {
                        let _ = open::that("https://my.telegram.org");
                    }
                    if link_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }

                    ui.add_space(16.0);

                    // API ID
                    egui::Grid::new("tg_config_grid")
                        .num_columns(2)
                        .spacing([12.0, 8.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("API ID").size(11.0).color(TEXT));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.tg_api_id)
                                    .desired_width(300.0)
                                    .hint_text("e.g. 12345678")
                            );
                            ui.end_row();

                            ui.label(egui::RichText::new("API Hash").size(11.0).color(TEXT));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.tg_api_hash)
                                    .desired_width(300.0)
                                    .hint_text("e.g. a1b2c3d4e5f6...")
                                    .password(true)
                            );
                            ui.end_row();

                            ui.label(egui::RichText::new("Phone").size(11.0).color(TEXT));
                            ui.add(
                                egui::TextEdit::singleline(&mut state.tg_phone)
                                    .desired_width(300.0)
                                    .hint_text("+1234567890")
                            );
                            ui.end_row();
                        });

                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(8.0);

                    // Channels
                    ui.label(
                        egui::RichText::new("CHANNELS TO MONITOR")
                            .size(11.0)
                            .color(TEXT)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Add Telegram channels/groups to monitor (e.g. @cryptoalpha, https://t.me/somechat)")
                            .size(10.0)
                            .color(DIM),
                    );
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        let input_resp = ui.add(
                            egui::TextEdit::singleline(&mut state.tg_channels_input)
                                .desired_width(300.0)
                                .hint_text("@channel or https://t.me/...")
                        );

                        let enter_pressed = input_resp.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter));

                        if (ui.add(
                            egui::Button::new(egui::RichText::new("ADD").size(10.0).color(GREEN))
                                .fill(egui::Color32::TRANSPARENT)
                                .stroke(egui::Stroke::new(1.0, GREEN))
                        ).clicked() || enter_pressed)
                            && !state.tg_channels_input.trim().is_empty()
                        {
                            let ch = state.tg_channels_input.trim().to_string();
                            if !state.tg_channels.contains(&ch) {
                                state.tg_channels.push(ch);
                            }
                            state.tg_channels_input.clear();
                        }
                    });

                    if !state.tg_channels.is_empty() {
                        ui.add_space(8.0);
                        let mut remove_idx = None;
                        ui.horizontal_wrapped(|ui| {
                            for (i, ch) in state.tg_channels.iter().enumerate() {
                                egui::Frame::none()
                                    .fill(egui::Color32::from_rgb(10, 20, 10))
                                    .stroke(egui::Stroke::new(1.0, GREEN))
                                    .rounding(egui::Rounding::same(10))
                                    .inner_margin(egui::Margin::symmetric(8, 3))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(ch).size(10.0).color(GREEN));
                                            let x_btn = ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new("x").size(9.0).color(DIM)
                                                ).sense(egui::Sense::click())
                                            );
                                            if x_btn.clicked() {
                                                remove_idx = Some(i);
                                            }
                                        });
                                    });
                            }
                        });
                        if let Some(idx) = remove_idx {
                            state.tg_channels.remove(idx);
                        }
                    }

                    ui.add_space(20.0);

                    // Save button
                    ui.horizontal(|ui| {
                        let can_save = !state.tg_api_id.trim().is_empty()
                            && !state.tg_api_hash.trim().is_empty();

                        let save_btn = ui.add_enabled(
                            can_save,
                            egui::Button::new(
                                egui::RichText::new("SAVE CONFIG & CONNECT")
                                    .size(12.0)
                                    .color(if can_save { egui::Color32::BLACK } else { DIM })
                                    .strong()
                            )
                            .fill(if can_save { GREEN } else { egui::Color32::from_rgb(30, 30, 30) })
                            .min_size(egui::vec2(200.0, 30.0))
                        );

                        if save_btn.clicked() && can_save {
                            save_telegram_config(state);
                        }
                    });

                    // Status message
                    if let Some(ref status) = state.tg_config_status {
                        ui.add_space(8.0);
                        let color = if status.starts_with("Error") { RED } else { GREEN };
                        ui.label(egui::RichText::new(status.as_str()).size(10.0).color(color));
                    }

                    ui.add_space(12.0);

                    // Instructions
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(15, 15, 10))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(40, 40, 20)))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("HOW IT WORKS").size(9.0).color(ORANGE).strong());
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new("1. Get API credentials from my.telegram.org (API development tools)").size(10.0).color(DIM));
                            ui.label(egui::RichText::new("2. Enter your API ID, API Hash, and phone number above").size(10.0).color(DIM));
                            ui.label(egui::RichText::new("3. Add channels you want to monitor").size(10.0).color(DIM));
                            ui.label(egui::RichText::new("4. Click Save — config is written to scrapers/telegram_scraper/config.json").size(10.0).color(DIM));
                            ui.label(egui::RichText::new("5. Run the scraper: cd scrapers/telegram_scraper && python tg_scraper.py").size(10.0).color(ORANGE));
                            ui.label(egui::RichText::new("6. First run will send a verification code to your Telegram").size(10.0).color(DIM));
                        });
                });
        });
    });
}

fn save_telegram_config(state: &mut AppState) {
    let config = serde_json::json!({
        "api_id": state.tg_api_id.trim().parse::<u64>().unwrap_or(0),
        "api_hash": state.tg_api_hash.trim(),
        "phone": state.tg_phone.trim(),
        "server_url": "http://localhost:3001",
        "monitor_chats": state.tg_channels,
    });

    let config_path = std::path::Path::new("scrapers/telegram_scraper/config.json");
    if let Some(parent) = config_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    match std::fs::write(config_path, serde_json::to_string_pretty(&config).unwrap_or_default()) {
        Ok(_) => {
            state.tg_config_status = Some(format!(
                "Config saved to {}. Run the scraper to connect.",
                config_path.display()
            ));
        }
        Err(e) => {
            state.tg_config_status = Some(format!("Error saving config: {}", e));
        }
    }
}

// ── Message Feed ────────────────────────────────────────────────

fn render_message_feed(ui: &mut egui::Ui, state: &mut AppState) {
    ui.add_space(8.0);

    if state.telegram_messages.is_empty() {
        render_empty_state(ui, state);
        return;
    }

    let filter_lower = state.telegram_filter.to_lowercase();
    let watched_lower: Vec<String> = state.watched_keywords.iter()
        .map(|k| k.to_lowercase())
        .collect();

    let filtered: Vec<&TelegramMessage> = state.telegram_messages.iter()
        .filter(|msg| {
            if filter_lower.is_empty() {
                return true;
            }
            let text_lower = msg.content.to_lowercase();
            text_lower.contains(&filter_lower)
                || msg.author.to_lowercase().contains(&filter_lower)
                || msg.source_name.to_lowercase().contains(&filter_lower)
        })
        .collect();

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{} shown", filtered.len()))
                .size(10.0)
                .color(DIM),
        );
    });
    ui.add_space(4.0);

    egui::ScrollArea::vertical()
        .id_salt("telegram_feed_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            for msg in filtered.iter().take(200) {
                let text_lower = msg.content.to_lowercase();
                let matches_watched = !watched_lower.is_empty()
                    && watched_lower.iter().any(|wk| text_lower.contains(wk.as_str()));

                let (bg, border_color, border_width) = if matches_watched {
                    (
                        egui::Color32::from_rgb(15, 30, 10),
                        egui::Color32::from_rgb(40, 100, 40),
                        1.5,
                    )
                } else {
                    (BG_SECONDARY, BORDER, 1.0)
                };

                egui::Frame::none()
                    .fill(bg)
                    .stroke(egui::Stroke::new(border_width, border_color))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if matches_watched {
                                ui.label(
                                    egui::RichText::new("*").size(10.0).color(GREEN).strong(),
                                );
                            }

                            ui.label(
                                egui::RichText::new("TG").size(9.0).color(GREEN).strong(),
                            );

                            if !msg.source_name.is_empty() {
                                ui.label(
                                    egui::RichText::new(&msg.source_name).size(10.0).color(TEXT),
                                );
                            }

                            if !msg.author.is_empty() && msg.author != msg.source_name {
                                ui.label(
                                    egui::RichText::new(format!("@{}", msg.author))
                                        .size(9.0)
                                        .color(DIM),
                                );
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format_timestamp(&msg.timestamp))
                                            .size(9.0)
                                            .color(DIM),
                                    );
                                },
                            );
                        });

                        ui.add_space(2.0);

                        if matches_watched && !watched_lower.is_empty() {
                            render_highlighted_text(ui, &msg.content, &watched_lower);
                        } else {
                            ui.label(egui::RichText::new(&msg.content).size(10.0).color(TEXT));
                        }

                        if let Some(ref url) = msg.url {
                            if !url.is_empty() {
                                ui.add_space(2.0);
                                let link_resp = ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(url)
                                            .size(9.0)
                                            .color(egui::Color32::from_rgb(80, 160, 230))
                                    ).sense(egui::Sense::click())
                                );
                                if link_resp.clicked() {
                                    let _ = open::that(url);
                                }
                                if link_resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                            }
                        }
                    });

                ui.add_space(2.0);
            }
        });
}

fn render_highlighted_text(ui: &mut egui::Ui, text: &str, watched_lower: &[String]) {
    ui.label(egui::RichText::new(text).size(10.0).color(TEXT));

    let text_lower = text.to_lowercase();
    let matched: Vec<&String> = watched_lower.iter()
        .filter(|wk| text_lower.contains(wk.as_str()))
        .collect();

    if !matched.is_empty() {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("matched:").size(8.0).color(DIM));
            for kw in matched {
                ui.label(egui::RichText::new(kw.as_str()).size(9.0).color(GREEN).strong());
            }
        });
    }
}

fn render_keyword_matches(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        ui.strong(egui::RichText::new("Keyword Matches").size(11.0).color(ORANGE));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("{} hits", state.keyword_matches.len()))
                    .size(9.0)
                    .color(DIM),
            );
        });
    });
    ui.separator();

    if state.keyword_matches.is_empty() {
        ui.add_space(20.0);
        if state.watched_keywords.is_empty() {
            ui.label(
                egui::RichText::new("Add keywords in the Narratives tab to start watching")
                    .size(10.0)
                    .color(DIM),
            );
        } else {
            ui.label(
                egui::RichText::new(format!(
                    "Watching {} keywords. Matches will appear here.",
                    state.watched_keywords.len()
                ))
                .size(10.0)
                .color(DIM),
            );
        }

        if !state.watched_keywords.is_empty() {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Watched:").size(9.0).color(DIM));
            ui.horizontal_wrapped(|ui| {
                for kw in &state.watched_keywords {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(30, 30, 10))
                        .stroke(egui::Stroke::new(1.0, ORANGE))
                        .rounding(egui::Rounding::same(10))
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(kw.as_str()).size(10.0).color(ORANGE));
                        });
                }
            });
        }
        return;
    }

    egui::ScrollArea::vertical()
        .id_salt("keyword_matches_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            for km in state.keyword_matches.iter().take(100) {
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(15, 25, 10))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(40, 80, 20)))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            egui::Frame::none()
                                .fill(egui::Color32::from_rgb(40, 40, 10))
                                .rounding(egui::Rounding::same(8))
                                .inner_margin(egui::Margin::symmetric(6, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(&km.keyword)
                                            .size(9.0)
                                            .color(ORANGE)
                                            .strong(),
                                    );
                                });

                            ui.label(egui::RichText::new(&km.source).size(9.0).color(GREEN));

                            if !km.channel.is_empty() {
                                ui.label(egui::RichText::new(&km.channel).size(9.0).color(DIM));
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format_timestamp(&km.timestamp))
                                            .size(9.0)
                                            .color(DIM),
                                    );
                                },
                            );
                        });

                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(&km.preview).size(10.0).color(TEXT));

                        if !km.author.is_empty() {
                            ui.label(
                                egui::RichText::new(format!("@{}", km.author)).size(9.0).color(DIM),
                            );
                        }
                    });

                ui.add_space(2.0);
            }
        });
}

fn render_empty_state(ui: &mut egui::Ui, state: &mut AppState) {
    ui.add_space(20.0);

    // Show scraper status if there's activity
    if state.tg_scraper_running || !state.tg_scraper_log.is_empty() || state.tg_scraper_exit_msg.is_some() {
        render_scraper_status(ui, state);
        return;
    }

    ui.add_space(20.0);
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new("Telegram Monitor").size(14.0).color(DIM));
        ui.add_space(12.0);
        ui.label(egui::RichText::new("No messages received yet").size(11.0).color(DIM));
        ui.add_space(20.0);

        if ui.add(
            egui::Button::new(
                egui::RichText::new("Connect Your Telegram")
                    .size(13.0)
                    .color(egui::Color32::BLACK)
                    .strong()
            )
            .fill(BLUE)
            .min_size(egui::vec2(200.0, 32.0))
        ).clicked() {
            state.tg_config_open = true;
        }

        ui.add_space(20.0);
        ui.label(
            egui::RichText::new("Add keywords in the Narratives tab watchlist to get highlighted alerts")
                .size(10.0)
                .color(egui::Color32::from_rgb(80, 200, 80)),
        );
    });
}

fn render_scraper_status(ui: &mut egui::Ui, state: &AppState) {
    ui.vertical_centered(|ui| {
        let (status_text, status_color) = if state.tg_scraper_running {
            ("SCRAPER RUNNING", GREEN)
        } else {
            ("SCRAPER STOPPED", RED)
        };
        ui.label(egui::RichText::new(status_text).size(12.0).color(status_color).strong());
        ui.add_space(4.0);

        if let Some(ref exit_msg) = state.tg_scraper_exit_msg {
            ui.label(egui::RichText::new(exit_msg).size(11.0).color(ORANGE));
            ui.add_space(8.0);
        }

        if state.tg_scraper_running {
            ui.label(
                egui::RichText::new("Waiting for messages from Telegram...")
                    .size(10.0)
                    .color(DIM),
            );
        }
    });

    if !state.tg_scraper_log.is_empty() {
        ui.add_space(12.0);
        ui.label(egui::RichText::new("Scraper Log").size(10.0).color(DIM).strong());
        ui.add_space(4.0);

        egui::Frame::none()
            .fill(egui::Color32::from_rgb(5, 5, 5))
            .stroke(egui::Stroke::new(1.0, BORDER))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("scraper_log_scroll")
                    .max_height(300.0)
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for line in &state.tg_scraper_log {
                            ui.label(
                                egui::RichText::new(line)
                                    .size(9.0)
                                    .color(if line.starts_with("[stderr]") { RED } else { DIM })
                                    .family(egui::FontFamily::Monospace),
                            );
                        }
                    });
            });
    }
}

fn format_timestamp(ts: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(ts)
        .map(|dt| dt.format("%b %d %H:%M").to_string())
        .unwrap_or_else(|_| ts.to_string())
}
