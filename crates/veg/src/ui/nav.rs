use crate::state::{AppState, VegPage};

pub fn render_nav(ui: &mut egui::Ui, state: &mut AppState) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("KAKASHI")
                .color(egui::Color32::WHITE)
                .strong()
                .size(14.0),
        );
        ui.label(
            egui::RichText::new("-VEG")
                .color(egui::Color32::from_rgb(80, 200, 80))
                .strong()
                .size(14.0),
        );

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        for page in VegPage::ALL {
            let is_active = state.active_page == page;
            let mut label_text = page.label().to_string();

            if matches!(page, VegPage::Telegram) && state.unread_keyword_count > 0 && !is_active {
                label_text = format!("{} ({})", label_text, state.unread_keyword_count);
            }

            let text = egui::RichText::new(&label_text)
                .size(10.0)
                .color(if is_active {
                    egui::Color32::WHITE
                } else if matches!(page, VegPage::Telegram) && state.unread_keyword_count > 0 {
                    egui::Color32::from_rgb(230, 150, 30)
                } else {
                    egui::Color32::from_rgb(68, 68, 68)
                });

            let btn = ui.add(
                egui::Button::new(text)
                    .fill(if is_active {
                        egui::Color32::from_rgba_premultiplied(255, 255, 255, 12)
                    } else {
                        egui::Color32::TRANSPARENT
                    })
                    .stroke(if is_active {
                        egui::Stroke::new(1.0, egui::Color32::from_rgb(26, 26, 26))
                    } else {
                        egui::Stroke::NONE
                    }),
            );

            if btn.clicked() {
                state.active_page = page;
                if matches!(page, VegPage::Telegram) {
                    state.unread_keyword_count = 0;
                }
            }
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let kw_count = state.watched_keywords.len();
            if kw_count > 0 {
                ui.label(
                    egui::RichText::new(format!("WATCHING: {} keywords", kw_count))
                        .size(9.0)
                        .color(egui::Color32::from_rgb(80, 200, 80)),
                );
            }
        });
    });
}
