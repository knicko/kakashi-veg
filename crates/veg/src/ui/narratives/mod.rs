use crate::state::{AppState, NarrativeTab};
use egui_plot::{Line, Plot, PlotPoints};
use kakashi_types::NarrativeSource;

const TEXT: egui::Color32 = egui::Color32::from_rgb(176, 176, 176);
const DIM: egui::Color32 = egui::Color32::from_rgb(85, 85, 85);
const GREEN: egui::Color32 = egui::Color32::from_rgb(80, 200, 80);
const RED: egui::Color32 = egui::Color32::from_rgb(220, 50, 50);
const ORANGE: egui::Color32 = egui::Color32::from_rgb(230, 150, 30);
const BLUE: egui::Color32 = egui::Color32::from_rgb(80, 160, 230);
const MAGENTA: egui::Color32 = egui::Color32::from_rgb(220, 50, 220);
const BG_SECONDARY: egui::Color32 = egui::Color32::from_rgb(10, 10, 10);
const BORDER: egui::Color32 = egui::Color32::from_rgb(26, 26, 26);

fn source_label(s: &NarrativeSource) -> &'static str {
    match s {
        NarrativeSource::Telegram => "TG",
        NarrativeSource::Twitter => "X",
        NarrativeSource::Mock => "MOCK",
    }
}

pub fn render_narratives(ui: &mut egui::Ui, state: &mut AppState) {
    render_header(ui, state);

    if !state.narrative_db_connected {
        render_disconnected(ui);
        return;
    }

    match state.narrative_tab {
        NarrativeTab::Keywords => draw_keywords(ui, state),
        NarrativeTab::Alerts => draw_alerts(ui, state),
        NarrativeTab::Summary => draw_summary(ui, state),
    }
}

// ── Header with tab selectors + keyword watchlist ─────────────────

fn render_header(ui: &mut egui::Ui, state: &mut AppState) {
    egui::Frame::none()
        .fill(BG_SECONDARY)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .inner_margin(egui::Margin::symmetric(16, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Narrative Pipeline")
                        .size(12.0)
                        .color(TEXT)
                        .strong(),
                );

                ui.add_space(20.0);

                for tab in [
                    NarrativeTab::Keywords,
                    NarrativeTab::Alerts,
                    NarrativeTab::Summary,
                ] {
                    let label = match tab {
                        NarrativeTab::Keywords => "Keywords",
                        NarrativeTab::Alerts => "Alerts",
                        NarrativeTab::Summary => "Summary",
                    };
                    ui.selectable_value(&mut state.narrative_tab, tab, label);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (status_text, status_color) = if state.narrative_db_connected {
                        ("CONNECTED", GREEN)
                    } else {
                        ("NOT CONNECTED", RED)
                    };
                    ui.label(egui::RichText::new(status_text).size(9.0).color(status_color));

                    if state.narrative_db_connected {
                        ui.label(
                            egui::RichText::new(format!(
                                "points: {} | alerts: {}",
                                state.narrative_data_points.len(),
                                state.narrative_alerts.len(),
                            ))
                            .size(9.0)
                            .color(DIM),
                        );
                    }
                });
            });

            // Keyword Watchlist bar
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("WATCHLIST")
                        .size(9.0)
                        .color(ORANGE)
                        .strong(),
                );
                ui.add_space(8.0);

                let input_resp = ui.add(
                    egui::TextEdit::singleline(&mut state.keyword_input)
                        .desired_width(150.0)
                        .hint_text("add keyword...")
                        .font(egui::TextStyle::Body),
                );

                let enter_pressed = input_resp.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if (ui.small_button("ADD").clicked() || enter_pressed)
                    && !state.keyword_input.trim().is_empty()
                {
                    let kw = state.keyword_input.trim().to_lowercase();
                    if !state.watched_keywords.contains(&kw) {
                        state.watched_keywords.push(kw);
                    }
                    state.keyword_input.clear();
                }

                ui.add_space(8.0);

                let mut remove_idx = None;
                for (i, kw) in state.watched_keywords.iter().enumerate() {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(30, 30, 10))
                        .stroke(egui::Stroke::new(1.0, ORANGE))
                        .rounding(egui::Rounding::same(10))
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(kw).size(10.0).color(ORANGE));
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
                if let Some(idx) = remove_idx {
                    state.watched_keywords.remove(idx);
                }
            });
        });
}

fn render_disconnected(ui: &mut egui::Ui) {
    ui.add_space(40.0);
    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new("Narrative Pipeline not connected")
                .size(14.0)
                .color(DIM),
        );
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("Set NARRATIVE_DB_PATH to your narrative.db file")
                .size(10.0)
                .color(DIM),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("or place it at data/narrative.db (in workspace root)")
                .size(10.0)
                .color(DIM),
        );
        ui.add_space(20.0);
        ui.label(
            egui::RichText::new("Run the Narrative Pipeline separately:")
                .size(10.0)
                .color(DIM),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("  cargo run -p narrative-pipeline -- run --interval 300")
                .size(10.0)
                .color(ORANGE),
        );
    });
}

// ── Keyword line colors ─────────────────────────────────────────

const KEYWORD_COLORS: [egui::Color32; 8] = [
    egui::Color32::from_rgb(230, 150, 30),  // orange
    egui::Color32::from_rgb(80, 200, 80),   // green
    egui::Color32::from_rgb(80, 160, 230),  // blue
    egui::Color32::from_rgb(220, 50, 220),  // magenta
    egui::Color32::from_rgb(220, 50, 50),   // red
    egui::Color32::from_rgb(50, 220, 220),  // cyan
    egui::Color32::from_rgb(200, 200, 80),  // yellow
    egui::Color32::from_rgb(180, 120, 220), // purple
];

// ── Tab 1: Keywords ─────────────────────────────────────────────

fn draw_keywords(ui: &mut egui::Ui, state: &mut AppState) {
    ui.add_space(8.0);

    if state.watched_keywords.is_empty() {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("Add keywords in the watchlist above to start tracking")
                    .size(11.0)
                    .color(DIM),
            );
        });
        return;
    }

    // Count matches per keyword across both Telegram messages and pipeline data points
    struct KeywordInfo {
        keyword: String,
        tg_count: u32,
        pipeline_count: u32,
        latest_msg: Option<String>,
        latest_time: Option<String>,
        matching_narratives: Vec<String>,
    }

    let mut infos: Vec<KeywordInfo> = state.watched_keywords.iter().map(|kw| {
        let kw_lower = kw.to_lowercase();

        let tg_count = state.telegram_messages.iter()
            .filter(|m| m.content.to_lowercase().contains(&kw_lower))
            .count() as u32;

        let pipeline_count = state.narrative_data_points.iter()
            .filter(|dp| dp.text.to_lowercase().contains(&kw_lower))
            .count() as u32;

        let latest = state.telegram_messages.iter()
            .find(|m| m.content.to_lowercase().contains(&kw_lower));
        let latest_msg = latest.map(|m| {
            if m.content.len() > 120 { format!("{}...", &m.content[..120]) } else { m.content.clone() }
        });
        let latest_time = latest.map(|m| m.timestamp.clone());

        let matching_narratives: Vec<String> = state.narratives.iter()
            .filter(|n| {
                n.label.to_lowercase().contains(&kw_lower)
                    || n.keywords.iter().any(|k| k.to_lowercase().contains(&kw_lower))
            })
            .take(3)
            .map(|n| n.label.clone())
            .collect();

        KeywordInfo { keyword: kw.clone(), tg_count, pipeline_count, latest_msg, latest_time, matching_narratives }
    }).collect();

    // Sort by total matches desc
    infos.sort_by(|a, b| (b.tg_count + b.pipeline_count).cmp(&(a.tg_count + a.pipeline_count)));

    // ── Velocity chart ──────────────────────────────────────────
    draw_velocity_chart(ui, state);
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        ui.strong("Watched Keywords");
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new(format!("{} keywords tracked", infos.len()))
                .size(10.0)
                .color(DIM),
        );
    });
    ui.add_space(8.0);

    egui::ScrollArea::vertical()
        .id_salt("keywords_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            for info in &infos {
                let total = info.tg_count + info.pipeline_count;
                let border_color = if total > 0 { ORANGE } else { BORDER };
                let bg = if total > 0 {
                    egui::Color32::from_rgb(15, 15, 8)
                } else {
                    BG_SECONDARY
                };

                egui::Frame::none()
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.0, border_color))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(&info.keyword)
                                    .size(13.0)
                                    .color(ORANGE)
                                    .strong(),
                            );

                            ui.add_space(16.0);

                            if info.tg_count > 0 {
                                ui.label(
                                    egui::RichText::new(format!("TG: {}", info.tg_count))
                                        .size(10.0)
                                        .color(GREEN),
                                );
                            }
                            if info.pipeline_count > 0 {
                                ui.label(
                                    egui::RichText::new(format!("Pipeline: {}", info.pipeline_count))
                                        .size(10.0)
                                        .color(BLUE),
                                );
                            }
                            if total == 0 {
                                ui.label(
                                    egui::RichText::new("no matches yet")
                                        .size(10.0)
                                        .color(DIM),
                                );
                            }

                            if !info.matching_narratives.is_empty() {
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    for n in &info.matching_narratives {
                                        egui::Frame::none()
                                            .fill(egui::Color32::from_rgb(20, 20, 30))
                                            .stroke(egui::Stroke::new(1.0, BLUE))
                                            .rounding(egui::Rounding::same(8))
                                            .inner_margin(egui::Margin::symmetric(6, 1))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    egui::RichText::new(n).size(9.0).color(BLUE),
                                                );
                                            });
                                    }
                                    ui.label(
                                        egui::RichText::new("narratives:").size(9.0).color(DIM),
                                    );
                                });
                            }
                        });

                        if let Some(ref msg) = info.latest_msg {
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("latest:").size(9.0).color(DIM),
                                );
                                if let Some(ref ts) = info.latest_time {
                                    ui.label(
                                        egui::RichText::new(format_timestamp(ts))
                                            .size(9.0)
                                            .color(DIM),
                                    );
                                }
                            });
                            ui.label(
                                egui::RichText::new(msg).size(10.0).color(TEXT),
                            );
                        }
                    });

                ui.add_space(4.0);
            }
        });
}

// ── Velocity chart: mentions per 15-min bucket ──────────────────

fn draw_velocity_chart(ui: &mut egui::Ui, state: &AppState) {
    if state.watched_keywords.is_empty() {
        return;
    }

    // Collect all timestamps from both telegram messages and pipeline data points
    // and bucket them into 15-minute intervals per keyword
    let bucket_secs: f64 = 15.0 * 60.0; // 15 minutes

    // Parse all message timestamps once
    let tg_parsed: Vec<(f64, &str)> = state.telegram_messages.iter()
        .filter_map(|m| {
            chrono::DateTime::parse_from_rfc3339(&m.timestamp)
                .ok()
                .map(|dt| (dt.timestamp() as f64, m.content.as_str()))
        })
        .collect();

    let dp_parsed: Vec<(f64, &str)> = state.narrative_data_points.iter()
        .filter_map(|dp| {
            chrono::DateTime::parse_from_rfc3339(&dp.timestamp)
                .ok()
                .map(|dt| (dt.timestamp() as f64, dp.text.as_str()))
        })
        .collect();

    if tg_parsed.is_empty() && dp_parsed.is_empty() {
        return;
    }

    // Find time range
    let all_times: Vec<f64> = tg_parsed.iter().map(|(t, _)| *t)
        .chain(dp_parsed.iter().map(|(t, _)| *t))
        .collect();
    let t_min = all_times.iter().cloned().fold(f64::INFINITY, f64::min);
    let t_max = all_times.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

    if (t_max - t_min).abs() < 1.0 {
        return; // not enough time spread for a chart
    }

    // Align bucket boundaries
    let bucket_start = (t_min / bucket_secs).floor() * bucket_secs;
    let bucket_end = (t_max / bucket_secs).ceil() * bucket_secs;
    let num_buckets = ((bucket_end - bucket_start) / bucket_secs).ceil() as usize;
    let num_buckets = num_buckets.max(1).min(500); // safety clamp

    // Build per-keyword bucket counts
    struct KeywordSeries {
        keyword: String,
        buckets: Vec<f64>,
        color_idx: usize,
    }

    let series: Vec<KeywordSeries> = state.watched_keywords.iter().enumerate().map(|(idx, kw)| {
        let kw_lower = kw.to_lowercase();
        let mut buckets = vec![0.0f64; num_buckets];

        for &(ts, content) in &tg_parsed {
            if content.to_lowercase().contains(&kw_lower) {
                let bi = ((ts - bucket_start) / bucket_secs).floor() as usize;
                if bi < num_buckets {
                    buckets[bi] += 1.0;
                }
            }
        }
        for &(ts, content) in &dp_parsed {
            if content.to_lowercase().contains(&kw_lower) {
                let bi = ((ts - bucket_start) / bucket_secs).floor() as usize;
                if bi < num_buckets {
                    buckets[bi] += 1.0;
                }
            }
        }

        KeywordSeries { keyword: kw.clone(), buckets, color_idx: idx }
    }).collect();

    // Only draw if at least one keyword has data
    let has_data = series.iter().any(|s| s.buckets.iter().any(|v| *v > 0.0));
    if !has_data {
        return;
    }

    // Chart header + legend
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("MENTION VELOCITY")
                .size(10.0)
                .color(TEXT)
                .strong(),
        );
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new("mentions per 15-min window")
                .size(9.0)
                .color(DIM),
        );
        ui.add_space(16.0);
        for s in &series {
            let color = KEYWORD_COLORS[s.color_idx % KEYWORD_COLORS.len()];
            ui.colored_label(color, egui::RichText::new(&format!("\u{2588} {}", s.keyword)).size(9.0));
            ui.add_space(8.0);
        }
    });
    ui.add_space(4.0);

    // Build the plot
    let plot = Plot::new("keyword_velocity_chart")
        .height(180.0)
        .show_axes([true, true])
        .show_grid(true)
        .allow_drag(true)
        .allow_zoom(true)
        .allow_scroll(true)
        .x_axis_formatter(|mark, _range| {
            let ts = mark.value as i64;
            chrono::DateTime::from_timestamp(ts, 0)
                .map(|dt| dt.format("%H:%M").to_string())
                .unwrap_or_default()
        })
        .label_formatter(|name, value| {
            let ts = value.x as i64;
            let time_str = chrono::DateTime::from_timestamp(ts, 0)
                .map(|dt| dt.format("%b %d %H:%M").to_string())
                .unwrap_or_default();
            format!("{}\n{}: {:.0} mentions", time_str, name, value.y)
        });

    plot.show(ui, |plot_ui| {
        for s in &series {
            let color = KEYWORD_COLORS[s.color_idx % KEYWORD_COLORS.len()];
            let points: Vec<[f64; 2]> = s.buckets.iter().enumerate().map(|(i, &count)| {
                let t = bucket_start + (i as f64 + 0.5) * bucket_secs; // center of bucket
                [t, count]
            }).collect();

            plot_ui.line(
                Line::new(PlotPoints::new(points))
                    .name(&s.keyword)
                    .color(color)
                    .width(2.0),
            );
        }
    });
}

// ── Tab 2: Alerts ───────────────────────────────────────────────

const HIGHLIGHT_BG: egui::Color32 = egui::Color32::from_rgb(30, 30, 10);
const HIGHLIGHT_BORDER: egui::Color32 = egui::Color32::from_rgb(80, 70, 20);
const WATCHED_BG: egui::Color32 = egui::Color32::from_rgb(10, 30, 10);
const WATCHED_BORDER: egui::Color32 = egui::Color32::from_rgb(20, 80, 20);

fn draw_alerts(ui: &mut egui::Ui, state: &mut AppState) {
    if state.alerts_panel_open {
        egui::SidePanel::right("alerts_side_panel")
            .resizable(true)
            .default_width(400.0)
            .min_width(280.0)
            .show_inside(ui, |ui| {
                draw_alerts_panel(ui, state);
            });
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.strong("Raw Feed");
        ui.add_space(8.0);
        let btn_label = if state.alerts_panel_open {
            format!("Alerts ({}) <<", state.narrative_alerts.len())
        } else {
            format!("Alerts ({}) >>", state.narrative_alerts.len())
        };
        if ui.small_button(btn_label).clicked() {
            state.alerts_panel_open = !state.alerts_panel_open;
        }
        ui.add_space(8.0);
        ui.label(egui::RichText::new("Filter:").size(10.0).color(DIM));
        ui.add(
            egui::TextEdit::singleline(&mut state.raw_feed_filter)
                .desired_width(200.0)
                .hint_text("keyword...")
        );
        if !state.raw_feed_filter.is_empty() {
            if ui.small_button("Clear").clicked() {
                state.raw_feed_filter.clear();
            }
        }
    });
    ui.add_space(4.0);

    if state.narrative_data_points.is_empty() {
        ui.label(egui::RichText::new("No data points yet. The pipeline ingests messages from X and Telegram.").color(DIM));
        return;
    }

    let highlight_info: Option<(String, Vec<String>)> = state.selected_alert_label.as_ref()
        .and_then(|sel| {
            state.narrative_alerts.iter()
                .find(|a| &a.label == sel)
                .map(|a| (a.label.to_lowercase(), a.keywords.iter().map(|k| k.to_lowercase()).collect()))
        });

    let watched_lower: Vec<String> = state.watched_keywords.iter()
        .map(|k| k.to_lowercase())
        .collect();

    let filter_lower = state.raw_feed_filter.to_lowercase();
    let filtered: Vec<_> = state.narrative_data_points.iter()
        .filter(|dp| {
            if filter_lower.is_empty() {
                return true;
            }
            let text_lower = dp.text.to_lowercase();
            text_lower.contains(&filter_lower)
                || dp.author.to_lowercase().contains(&filter_lower)
                || dp.channel.to_lowercase().contains(&filter_lower)
        })
        .collect();

    let highlighted_count = if let Some((ref lbl, ref kws)) = highlight_info {
        filtered.iter().filter(|dp| dp_matches_alert(&dp.text, lbl, kws)).count()
    } else {
        0
    };

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(format!("{} shown", filtered.len())).size(10.0).color(DIM));
        if highlighted_count > 0 {
            if let Some(ref sel) = state.selected_alert_label {
                ui.label(egui::RichText::new(format!("  {} matched \"{}\"", highlighted_count, sel)).size(10.0).color(ORANGE));
            }
        }
    });
    ui.add_space(4.0);

    egui::ScrollArea::vertical()
        .id_salt("alerts_raw_feed_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            for dp in filtered.iter().take(200) {
                let is_highlighted = highlight_info.as_ref()
                    .map(|(lbl, kws)| dp_matches_alert(&dp.text, lbl, kws))
                    .unwrap_or(false);

                let matches_watched = !watched_lower.is_empty() && {
                    let text_lower = dp.text.to_lowercase();
                    watched_lower.iter().any(|wk| text_lower.contains(wk.as_str()))
                };

                let (bg, border) = if is_highlighted {
                    (HIGHLIGHT_BG, HIGHLIGHT_BORDER)
                } else if matches_watched {
                    (WATCHED_BG, WATCHED_BORDER)
                } else {
                    (BG_SECONDARY, BORDER)
                };

                egui::Frame::none()
                    .fill(bg)
                    .stroke(egui::Stroke::new(if is_highlighted || matches_watched { 1.5 } else { 1.0 }, border))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if is_highlighted {
                                ui.label(egui::RichText::new("!").size(9.0).color(ORANGE).strong());
                            }
                            if matches_watched {
                                ui.label(egui::RichText::new("*").size(9.0).color(GREEN).strong());
                            }
                            let src_color = match dp.source {
                                NarrativeSource::Twitter => BLUE,
                                NarrativeSource::Telegram => GREEN,
                                NarrativeSource::Mock => DIM,
                            };
                            ui.colored_label(src_color,
                                egui::RichText::new(source_label(&dp.source)).size(9.0).strong()
                            );
                            if !dp.author.is_empty() {
                                ui.label(egui::RichText::new(&dp.author).size(10.0).color(TEXT));
                            }
                            if !dp.channel.is_empty() {
                                ui.label(egui::RichText::new(format!("#{}", dp.channel)).size(9.0).color(DIM));
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(format_timestamp(&dp.timestamp)).size(9.0).color(DIM));
                            });
                        });
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(&dp.text).size(10.0).color(TEXT));

                        let has_engagement = dp.likes.is_some() || dp.retweets.is_some() || dp.views.is_some();
                        if has_engagement {
                            ui.add_space(2.0);
                            ui.horizontal(|ui| {
                                if let Some(likes) = dp.likes {
                                    ui.label(egui::RichText::new(format!("{} likes", format_count(likes as u64))).size(9.0).color(DIM));
                                }
                                if let Some(rts) = dp.retweets {
                                    ui.label(egui::RichText::new(format!("{} RTs", format_count(rts as u64))).size(9.0).color(DIM));
                                }
                                if let Some(views) = dp.views {
                                    ui.label(egui::RichText::new(format!("{} views", format_count(views))).size(9.0).color(DIM));
                                }
                                if let Some(followers) = dp.followers {
                                    ui.label(egui::RichText::new(format!("{} followers", format_count(followers as u64))).size(9.0).color(DIM));
                                }
                            });
                        }
                    });
                ui.add_space(2.0);
            }
        });
}

fn draw_alerts_panel(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        ui.strong(format!("Alerts ({})", state.narrative_alerts.len()));
        if state.selected_alert_label.is_some() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Clear").clicked() {
                    state.selected_alert_label = None;
                }
            });
        }
    });
    ui.add_space(4.0);

    if state.narrative_alerts.is_empty() {
        ui.label(egui::RichText::new("No alerts yet.").color(DIM));
        return;
    }

    ui.label(egui::RichText::new("Click an alert to highlight matching messages").size(10.0).color(DIM));
    ui.add_space(4.0);

    egui::ScrollArea::vertical()
        .id_salt("alerts_panel_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            let alerts_snapshot: Vec<_> = state.narrative_alerts.iter()
                .map(|a| (a.label.clone(), a.trigger.clone(), a.breakout_at.clone(), a.keywords.clone()))
                .collect();

            let mut new_selection = state.selected_alert_label.clone();

            for (label, trigger, breakout_at, keywords) in &alerts_snapshot {
                let is_selected = state.selected_alert_label.as_deref() == Some(label.as_str());

                let frame_bg = if is_selected {
                    egui::Color32::from_rgb(20, 20, 30)
                } else {
                    BG_SECONDARY
                };
                let frame_border = if is_selected { BLUE } else { BORDER };

                let resp = egui::Frame::none()
                    .fill(frame_bg)
                    .stroke(egui::Stroke::new(if is_selected { 1.5 } else { 1.0 }, frame_border))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.colored_label(
                                trigger_to_color(trigger),
                                egui::RichText::new(trigger_to_label(trigger)).size(10.0).strong(),
                            );
                            ui.label(egui::RichText::new(label).strong());
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format_timestamp(breakout_at)).size(9.0).color(DIM));
                            ui.label(egui::RichText::new(format_age(breakout_at)).size(9.0).color(DIM));
                        });
                        ui.label(egui::RichText::new(keywords.join(", ")).size(9.0).color(DIM));
                    });

                let resp = resp.response.interact(egui::Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked() {
                    if is_selected {
                        new_selection = None;
                    } else {
                        new_selection = Some(label.clone());
                    }
                }

                ui.add_space(4.0);
            }

            state.selected_alert_label = new_selection;
        });
}

fn dp_matches_alert(text: &str, label_lower: &str, keywords_lower: &[String]) -> bool {
    let text_lower = text.to_lowercase();
    text_lower.contains(label_lower)
        || keywords_lower.iter().any(|kw| text_lower.contains(kw.as_str()))
}

// ── Tab 3: Summary — word mentions by Telegram group ────────────

fn draw_summary(ui: &mut egui::Ui, state: &mut AppState) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.strong("Keyword Mentions by Channel");
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("How many times each watched keyword appears per Telegram group")
                .size(10.0)
                .color(DIM),
        );
    });
    ui.add_space(4.0);

    if state.watched_keywords.is_empty() {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("Add keywords in the watchlist above to see mention counts")
                    .size(11.0)
                    .color(DIM),
            );
        });
        return;
    }

    if state.telegram_messages.is_empty() {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("No Telegram messages yet. Connect Telegram to start monitoring.")
                    .size(11.0)
                    .color(DIM),
            );
        });
        return;
    }

    // Build counts: keyword -> channel -> count
    let mut counts: std::collections::BTreeMap<String, std::collections::BTreeMap<String, u32>> =
        std::collections::BTreeMap::new();
    let mut channels: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut total_per_keyword: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();

    for kw in &state.watched_keywords {
        counts.insert(kw.clone(), std::collections::BTreeMap::new());
        total_per_keyword.insert(kw.clone(), 0);
    }

    for msg in &state.telegram_messages {
        let text_lower = msg.content.to_lowercase();
        let channel = if msg.source_name.is_empty() {
            "Unknown".to_string()
        } else {
            msg.source_name.clone()
        };
        channels.insert(channel.clone());

        for kw in &state.watched_keywords {
            if text_lower.contains(kw.as_str()) {
                *counts.entry(kw.clone()).or_default().entry(channel.clone()).or_insert(0) += 1;
                *total_per_keyword.entry(kw.clone()).or_insert(0) += 1;
            }
        }
    }

    let channels_vec: Vec<String> = channels.into_iter().collect();

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!(
                "{} keywords  |  {} channels  |  {} messages scanned",
                state.watched_keywords.len(),
                channels_vec.len(),
                state.telegram_messages.len(),
            ))
            .size(10.0)
            .color(DIM),
        );
    });
    ui.add_space(8.0);

    egui::ScrollArea::both()
        .id_salt("summary_table_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            let num_cols = channels_vec.len() + 2;
            egui::Grid::new("summary_grid")
                .num_columns(num_cols)
                .striped(true)
                .min_col_width(60.0)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.strong(egui::RichText::new("Keyword").size(11.0));
                    for ch in &channels_vec {
                        ui.strong(egui::RichText::new(ch).size(10.0).color(GREEN));
                    }
                    ui.strong(egui::RichText::new("Total").size(11.0).color(ORANGE));
                    ui.end_row();

                    let mut sorted_keywords: Vec<&String> = state.watched_keywords.iter().collect();
                    sorted_keywords.sort_by(|a, b| {
                        let ta = total_per_keyword.get(*b).copied().unwrap_or(0);
                        let tb = total_per_keyword.get(*a).copied().unwrap_or(0);
                        ta.cmp(&tb)
                    });

                    for kw in sorted_keywords {
                        let total = total_per_keyword.get(kw).copied().unwrap_or(0);
                        let kw_color = if total > 0 { ORANGE } else { DIM };
                        ui.label(egui::RichText::new(kw).size(11.0).color(kw_color).strong());

                        let channel_counts = counts.get(kw);
                        for ch in &channels_vec {
                            let count = channel_counts
                                .and_then(|m| m.get(ch))
                                .copied()
                                .unwrap_or(0);
                            let (text, color) = if count == 0 {
                                ("\u{2014}".to_string(), egui::Color32::from_rgb(40, 40, 40))
                            } else {
                                (format!("{}", count), GREEN)
                            };
                            ui.label(egui::RichText::new(text).size(11.0).color(color));
                        }

                        let total_color = if total > 0 { ORANGE } else { DIM };
                        ui.label(egui::RichText::new(format!("{}", total)).size(11.0).color(total_color).strong());
                        ui.end_row();
                    }
                });
        });
}

// ── Trigger Helpers ──────────────────────────────────────────────

fn trigger_to_color(trigger: &str) -> egui::Color32 {
    if trigger.contains("cross_tier") { RED }
    else if trigger.contains("velocity") { ORANGE }
    else if trigger.contains("new_entrant") { BLUE }
    else if trigger.contains("viral") { MAGENTA }
    else { DIM }
}

fn trigger_to_label(trigger: &str) -> &str {
    if trigger.contains("cross_tier") { "CROSS-TIER" }
    else if trigger.contains("velocity") { "VELOCITY SPIKE" }
    else if trigger.contains("new_entrant") { "NEW ENTRANT" }
    else if trigger.contains("viral") { "VIRAL" }
    else { trigger }
}

// ── Helpers ─────────────────────────────────────────────────────

fn format_timestamp(ts: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(ts)
        .map(|dt| dt.format("%b %d %H:%M").to_string())
        .unwrap_or_else(|_| ts.to_string())
}

fn format_age(ts: &str) -> String {
    let Ok(dt) = chrono::DateTime::parse_from_rfc3339(ts) else {
        return "?".to_string();
    };
    let now = chrono::Utc::now();
    let elapsed = now.signed_duration_since(dt);
    let mins = elapsed.num_minutes();

    if mins < 60 {
        format!("{}m ago", mins)
    } else if mins < 1440 {
        format!("{:.1}h ago", mins as f64 / 60.0)
    } else {
        format!("{:.1}d ago", mins as f64 / 1440.0)
    }
}

fn format_count(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        format!("{}", n)
    }
}
