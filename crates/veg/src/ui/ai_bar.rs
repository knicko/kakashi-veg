use crate::bridge::{Bridge, UiCommand};
use crate::state::{AppState, AiRole, AiMessage};

const TEXT: egui::Color32 = egui::Color32::from_rgb(176, 176, 176);
const DIM: egui::Color32 = egui::Color32::from_rgb(85, 85, 85);
const GREEN: egui::Color32 = egui::Color32::from_rgb(74, 158, 74);
const RED: egui::Color32 = egui::Color32::from_rgb(158, 74, 74);
const AMBER: egui::Color32 = egui::Color32::from_rgb(158, 158, 74);
const BG_OVERLAY: egui::Color32 = egui::Color32::from_rgb(8, 8, 8);
const BG_INPUT: egui::Color32 = egui::Color32::from_rgb(5, 5, 5);
const BORDER: egui::Color32 = egui::Color32::from_rgb(26, 26, 26);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(40, 40, 40);

const MAX_HISTORY_TURNS: usize = 10;
const MAX_API_HISTORY_TURNS: usize = 6;

pub fn render_ai_bar(ctx: &egui::Context, state: &mut AppState, bridge: &Bridge) {
    let screen_rect = ctx.screen_rect();

    egui::Area::new(egui::Id::new("ai_bar_backdrop"))
        .fixed_pos(screen_rect.min)
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            ui.painter().rect_filled(
                screen_rect,
                0.0,
                egui::Color32::from_rgba_premultiplied(0, 0, 0, 180),
            );
            let resp = ui.allocate_rect(screen_rect, egui::Sense::click());
            if resp.clicked() {
                state.ai_bar_open = false;
            }
        });

    let bar_width = (screen_rect.width() * 0.6).max(500.0).min(800.0);
    let bar_max_height = screen_rect.height() * 0.7;
    let bar_x = (screen_rect.width() - bar_width) / 2.0;
    let bar_y = screen_rect.height() * 0.12;

    egui::Area::new(egui::Id::new("ai_bar_window"))
        .fixed_pos(egui::pos2(bar_x, bar_y))
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(BG_OVERLAY)
                .stroke(egui::Stroke::new(1.0, BORDER))
                .inner_margin(egui::Margin::same(0))
                .show(ui, |ui| {
                    ui.set_width(bar_width);
                    ui.set_max_height(bar_max_height);

                    render_header(ui, state);
                    render_conversation(ui, state, bar_width, bar_max_height);
                    render_input(ui, state, bridge, bar_width);
                });
        });

    if state.ai_is_streaming {
        ctx.request_repaint();
    }
}

fn render_header(ui: &mut egui::Ui, state: &mut AppState) {
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(12, 12, 12))
        .inner_margin(egui::Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("AI COMMAND BAR")
                        .size(10.0)
                        .color(AMBER)
                        .strong(),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("claude-haiku-4-5")
                        .size(8.0)
                        .color(DIM),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new("ESC").size(8.0).color(DIM))
                                .fill(ACCENT),
                        )
                        .clicked()
                    {
                        state.ai_bar_open = false;
                    }

                    if !state.ai_messages.is_empty() {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("CLEAR").size(8.0).color(DIM),
                                )
                                .fill(egui::Color32::TRANSPARENT),
                            )
                            .clicked()
                        {
                            state.ai_messages.clear();
                            state.ai_error = None;
                        }
                    }
                });
            });
        });
}

fn render_conversation(
    ui: &mut egui::Ui,
    state: &mut AppState,
    bar_width: f32,
    bar_max_height: f32,
) {
    let history_height = bar_max_height - 80.0;

    let mut scroll = egui::ScrollArea::vertical()
        .id_salt("ai_bar_scroll")
        .max_height(history_height)
        .auto_shrink(false)
        .stick_to_bottom(true);

    if state.ai_scroll_to_bottom {
        scroll = scroll.scroll_bar_visibility(
            egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
        );
        state.ai_scroll_to_bottom = false;
    }

    scroll.show(ui, |ui| {
        ui.set_width(bar_width - 16.0);

        if state.ai_messages.is_empty() && state.ai_streaming_buffer.is_empty() {
            ui.add_space(20.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("Ask anything about your Telegram data or narratives.")
                        .size(11.0)
                        .color(DIM),
                );
                ui.add_space(8.0);
                ui.label(egui::RichText::new("EXAMPLES").size(8.0).color(DIM));
                ui.add_space(4.0);
                for example in [
                    "What keywords are trending fastest right now?",
                    "Summarize what Telegram channels are talking about",
                    "Any topics matching my watched keywords?",
                    "What are the top narratives this week?",
                ] {
                    ui.label(
                        egui::RichText::new(format!("  > {}", example))
                            .size(9.0)
                            .color(egui::Color32::from_rgb(100, 100, 100)),
                    );
                }
            });
            ui.add_space(20.0);
        }

        for msg in &state.ai_messages {
            render_message(ui, msg);
        }

        if !state.ai_streaming_buffer.is_empty() {
            let streaming_msg = AiMessage {
                role: AiRole::Assistant,
                content: state.ai_streaming_buffer.clone(),
            };
            render_message(ui, &streaming_msg);

            ui.horizontal(|ui| {
                ui.add_space(12.0);
                let time = ui.input(|i| i.time);
                if (time * 3.0).sin() > 0.0 {
                    ui.label(egui::RichText::new("\u{2588}").size(10.0).color(AMBER));
                }
            });
        }

        if state.ai_is_streaming && state.ai_streaming_buffer.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Thinking...").size(10.0).color(AMBER));
            });
        }

        if let Some(ref err) = state.ai_error {
            ui.add_space(4.0);
            egui::Frame::none()
                .fill(egui::Color32::from_rgb(30, 5, 5))
                .stroke(egui::Stroke::new(1.0, RED))
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.label(egui::RichText::new(format!("ERROR: {}", err)).size(9.0).color(RED));
                });
        }
    });
}

fn render_message(ui: &mut egui::Ui, msg: &AiMessage) {
    let (label, label_color, content_color, bg) = match msg.role {
        AiRole::User => ("YOU", AMBER, TEXT, egui::Color32::from_rgb(12, 12, 10)),
        AiRole::Assistant => (
            "AI",
            GREEN,
            egui::Color32::from_rgb(200, 200, 200),
            egui::Color32::from_rgb(8, 12, 8),
        ),
    };

    egui::Frame::none()
        .fill(bg)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(label).size(8.0).color(label_color).strong());
            ui.add_space(2.0);
            ui.label(egui::RichText::new(&msg.content).size(11.0).color(content_color));
        });

    ui.add_space(2.0);
}

fn render_input(ui: &mut egui::Ui, state: &mut AppState, bridge: &Bridge, bar_width: f32) {
    egui::Frame::none()
        .fill(BG_INPUT)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(">").size(12.0).color(AMBER).strong());

                let input_resp = ui.add(
                    egui::TextEdit::singleline(&mut state.ai_input)
                        .desired_width(bar_width - 80.0)
                        .hint_text("Ask about your data...")
                        .font(egui::TextStyle::Body),
                );

                if !state.ai_is_streaming {
                    input_resp.request_focus();
                }

                if input_resp.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && !state.ai_input.trim().is_empty()
                    && !state.ai_is_streaming
                {
                    submit_query(state, bridge);
                }
            });
        });
}

fn submit_query(state: &mut AppState, bridge: &Bridge) {
    let user_text = state.ai_input.trim().to_string();
    if user_text.is_empty() {
        return;
    }

    state.ai_messages.push(AiMessage {
        role: AiRole::User,
        content: user_text.clone(),
    });

    while state.ai_messages.len() > MAX_HISTORY_TURNS * 2 {
        state.ai_messages.remove(0);
    }

    let system_prompt = build_system_prompt(state);

    let history: Vec<(String, String)> = state
        .ai_messages
        .iter()
        .rev()
        .skip(1)
        .take(MAX_API_HISTORY_TURNS * 2)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|m| {
            let role = match m.role {
                AiRole::User => "user".to_string(),
                AiRole::Assistant => "assistant".to_string(),
            };
            (role, m.content.clone())
        })
        .collect();

    state.ai_input.clear();
    state.ai_is_streaming = true;
    state.ai_error = None;
    state.ai_streaming_buffer.clear();
    state.ai_scroll_to_bottom = true;

    bridge.send_command(UiCommand::AiQuery {
        user_message: user_text,
        system_prompt,
        history,
    });
}

fn build_system_prompt(state: &AppState) -> String {
    let mut prompt = String::with_capacity(4000);

    prompt.push_str(
        "You are the AI assistant inside Kakashi-Veg, a simplified terminal for monitoring \
         Telegram chats and narrative trends. Answer the user's questions about the data they \
         are seeing. Be concise, direct, and use terminal-style language. Reference specific \
         data points when available. Keep responses to 2-3 short paragraphs maximum.\n\n",
    );

    prompt.push_str(&format!(
        "Current page: {}\n\n",
        state.active_page.label()
    ));

    // Watched keywords
    if !state.watched_keywords.is_empty() {
        prompt.push_str("## Watched Keywords\n");
        prompt.push_str(&state.watched_keywords.join(", "));
        prompt.push_str("\n\n");
    }

    // Recent telegram messages
    if !state.telegram_messages.is_empty() {
        prompt.push_str("## Recent Telegram Messages\n");
        for msg in state.telegram_messages.iter().take(20) {
            let preview = if msg.content.len() > 200 {
                format!("{}...", &msg.content[..200])
            } else {
                msg.content.clone()
            };
            prompt.push_str(&format!(
                "[TG] {} @{}: {}\n",
                msg.source_name, msg.author, preview,
            ));
        }
        prompt.push('\n');
    }

    // Narratives (top 15)
    if !state.narratives.is_empty() {
        prompt.push_str("## Trending Narratives (by score)\n");
        for (i, n) in state.narratives.iter().take(15).enumerate() {
            let sources: Vec<&str> = n.sources.iter().map(|s| s.label()).collect();
            let kw = n.keywords.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
            prompt.push_str(&format!(
                "{}. {} — score:{:.1} vel:{:.0}% vol:{} [{}] kw:[{}]\n",
                i + 1,
                n.label,
                n.score,
                n.velocity,
                n.volume,
                sources.join(", "),
                kw,
            ));
        }
        prompt.push('\n');
    }

    // Recent briefings
    if !state.narrative_briefings.is_empty() {
        prompt.push_str("## AI Briefings\n");
        for b in state.narrative_briefings.iter().take(5) {
            prompt.push_str(&format!(
                "- {} [{}]: {}\n",
                b.topic, b.trigger, b.briefing,
            ));
        }
        prompt.push('\n');
    }

    // Top author signals
    if !state.narrative_signals.is_empty() {
        prompt.push_str("## Early Callers (by signal strength)\n");
        for s in state.narrative_signals.iter().take(10) {
            prompt.push_str(&format!(
                "@{} [{}] sig:{:.2} calls:{} hit:{:.0}% lead:{:.1}h\n",
                s.author,
                s.source.label(),
                s.early_signal,
                s.topics_called_early,
                s.hit_rate * 100.0,
                s.avg_lead_hours,
            ));
        }
        prompt.push('\n');
    }

    // Recent data points
    if !state.narrative_data_points.is_empty() {
        prompt.push_str("## Recent Pipeline Messages (newest first)\n");
        for dp in state.narrative_data_points.iter().take(20) {
            let preview = if dp.text.len() > 200 {
                format!("{}...", &dp.text[..200])
            } else {
                dp.text.clone()
            };
            prompt.push_str(&format!(
                "[{}] {} @{}: {}\n",
                dp.source.label(),
                dp.channel,
                dp.author,
                preview,
            ));
        }
        prompt.push('\n');
    }

    prompt
}
