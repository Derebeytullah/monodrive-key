//! shadcn/ui "zinc" dark palette applied to egui.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, TextStyle, vec2};

pub const BG: Color32 = Color32::from_rgb(0x09, 0x09, 0x0b);
pub const CARD: Color32 = Color32::from_rgb(0x18, 0x18, 0x1b);
pub const CARD_HOVER: Color32 = Color32::from_rgb(0x1f, 0x1f, 0x23);
pub const BORDER: Color32 = Color32::from_rgb(0x27, 0x27, 0x2a);
pub const INPUT_BORDER: Color32 = Color32::from_rgb(0x3f, 0x3f, 0x46);
pub const MUTED: Color32 = Color32::from_rgb(0xa1, 0xa1, 0xaa);
pub const SUBTLE: Color32 = Color32::from_rgb(0x71, 0x71, 0x7a);
pub const FG: Color32 = Color32::from_rgb(0xfa, 0xfa, 0xfa);
pub const PRIMARY_FG: Color32 = Color32::from_rgb(0x18, 0x18, 0x1b);
pub const RING: Color32 = Color32::from_rgb(0xd4, 0xd4, 0xd8);
pub const DESTRUCTIVE: Color32 = Color32::from_rgb(0xef, 0x44, 0x44);
pub const SUCCESS: Color32 = Color32::from_rgb(0x22, 0xc5, 0x5e);

pub const RADIUS: u8 = 8;
pub const WINDOW_RADIUS: u8 = 12;

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Heading, FontId::new(17.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();

        let s = &mut style.spacing;
        s.item_spacing = vec2(8.0, 8.0);
        s.button_padding = vec2(12.0, 7.0);
        s.interact_size.y = 32.0;
        s.window_margin = Margin::same(16);

        let v = &mut style.visuals;
        v.dark_mode = true;
        v.override_text_color = Some(FG);
        v.panel_fill = BG;
        v.window_fill = CARD;
        v.window_stroke = Stroke::new(1.0, BORDER);
        v.window_corner_radius = CornerRadius::same(RADIUS);
        v.menu_corner_radius = CornerRadius::same(RADIUS);
        v.extreme_bg_color = BG;
        v.text_edit_bg_color = Some(BG);
        v.faint_bg_color = CARD;
        v.error_fg_color = DESTRUCTIVE;
        v.selection.bg_fill = Color32::from_rgb(0x3f, 0x3f, 0x46);
        v.selection.stroke = Stroke::new(1.0, RING);
        v.text_cursor.stroke = Stroke::new(1.5, FG);
        v.slider_trailing_fill = true;

        let radius = CornerRadius::same(RADIUS);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = CARD;
        w.noninteractive.weak_bg_fill = CARD;
        w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        w.noninteractive.fg_stroke = Stroke::new(1.0, FG);
        w.noninteractive.corner_radius = radius;

        w.inactive.bg_fill = BORDER; // slider rail, checkbox box
        w.inactive.weak_bg_fill = CARD;
        w.inactive.bg_stroke = Stroke::new(1.0, INPUT_BORDER);
        w.inactive.fg_stroke = Stroke::new(1.0, FG);
        w.inactive.corner_radius = radius;

        w.hovered.bg_fill = CARD_HOVER;
        w.hovered.weak_bg_fill = CARD_HOVER;
        w.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x52, 0x52, 0x5b));
        w.hovered.fg_stroke = Stroke::new(1.0, FG);
        w.hovered.corner_radius = radius;
        w.hovered.expansion = 0.0;

        w.active.bg_fill = BORDER;
        w.active.weak_bg_fill = BORDER;
        w.active.bg_stroke = Stroke::new(1.0, RING);
        w.active.fg_stroke = Stroke::new(1.0, FG);
        w.active.corner_radius = radius;
        w.active.expansion = 0.0;

        w.open = w.active;
    });
}
