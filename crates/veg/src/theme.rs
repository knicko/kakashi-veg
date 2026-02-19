use egui::{Color32, FontFamily, FontId, Rounding, Stroke, Style, TextStyle, Visuals, FontDefinitions};

/// Bloomberg Terminal aesthetic: near-black background, Courier New monospace,
/// uppercase headers, zero rounding, minimal borders.
pub fn apply_bloomberg_theme(ctx: &egui::Context) {
    // Fonts — use Courier New / monospace
    let mut fonts = FontDefinitions::default();

    // Add Courier New as preferred monospace font
    // eframe includes a default monospace font; we set all text to use it
    fonts.families.entry(FontFamily::Proportional).or_default()
        .insert(0, "Hack".to_string());

    // Set all text styles to monospace
    let mut style = Style::default();

    style.text_styles = [
        (TextStyle::Small, FontId::new(10.0, FontFamily::Monospace)),
        (TextStyle::Body, FontId::new(12.0, FontFamily::Monospace)),
        (TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
        (TextStyle::Button, FontId::new(11.0, FontFamily::Monospace)),
        (TextStyle::Heading, FontId::new(14.0, FontFamily::Monospace)),
    ]
    .into();

    // Bloomberg color palette
    let bg_primary = Color32::from_rgb(3, 3, 3);       // #030303
    let bg_secondary = Color32::from_rgb(5, 5, 5);     // #050505
    let bg_tertiary = Color32::from_rgb(10, 10, 10);   // #0a0a0a
    let border = Color32::from_rgb(26, 26, 26);        // #1a1a1a
    let text_primary = Color32::from_rgb(176, 176, 176); // #b0b0b0
    let text_highlight = Color32::WHITE;                  // #ffffff

    let mut visuals = Visuals::dark();

    // Window / panel backgrounds
    visuals.window_fill = bg_secondary;
    visuals.panel_fill = bg_primary;
    visuals.extreme_bg_color = bg_primary;
    visuals.faint_bg_color = bg_tertiary;

    // Zero rounding everywhere
    visuals.window_corner_radius = Rounding::ZERO;
    visuals.menu_corner_radius = Rounding::ZERO;

    // Window stroke
    visuals.window_stroke = Stroke::new(1.0, border);

    // Widget styles — noninteractive
    visuals.widgets.noninteractive.bg_fill = bg_tertiary;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, text_primary);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);
    visuals.widgets.noninteractive.corner_radius = Rounding::ZERO;

    // Widget styles — inactive (hoverable but not hovered)
    visuals.widgets.inactive.bg_fill = bg_tertiary;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, text_primary);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, border);
    visuals.widgets.inactive.corner_radius = Rounding::ZERO;

    // Widget styles — hovered
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(20, 20, 20);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, text_highlight);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(51, 51, 51));
    visuals.widgets.hovered.corner_radius = Rounding::ZERO;

    // Widget styles — active (pressed)
    visuals.widgets.active.bg_fill = Color32::from_rgb(30, 30, 30);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, text_highlight);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, text_highlight);
    visuals.widgets.active.corner_radius = Rounding::ZERO;

    // Widget styles — open (e.g. combo box open)
    visuals.widgets.open.bg_fill = bg_secondary;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, text_highlight);
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, border);
    visuals.widgets.open.corner_radius = Rounding::ZERO;

    // Selection
    visuals.selection.bg_fill = Color32::from_rgba_premultiplied(255, 255, 255, 15);
    visuals.selection.stroke = Stroke::new(1.0, text_highlight);

    // Separator
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, border);

    style.visuals = visuals;

    // Spacing
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 3.0);
    style.spacing.window_margin = egui::Margin::same(8);

    ctx.set_style(style);
}
