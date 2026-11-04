//! Small shadcn-flavoured widgets on top of egui primitives.

use super::theme::*;
use eframe::egui::{
    self, Button, Color32, CornerRadius, Margin, Response, RichText, Stroke, TextEdit, Ui, Vec2,
};

pub enum Variant {
    Primary,
    Outline,
    Ghost,
    Destructive,
}

pub fn button(ui: &mut Ui, text: &str, variant: Variant) -> Response {
    let (fill, fg, stroke) = match variant {
        Variant::Primary => (FG, PRIMARY_FG, Stroke::NONE),
        Variant::Outline => (Color32::TRANSPARENT, FG, Stroke::new(1.0, INPUT_BORDER)),
        Variant::Ghost => (Color32::TRANSPARENT, FG, Stroke::NONE),
        Variant::Destructive => (DESTRUCTIVE, FG, Stroke::NONE),
    };
    let hovered_fill = match variant {
        Variant::Primary => Color32::from_rgb(0xe4, 0xe4, 0xe7),
        Variant::Destructive => Color32::from_rgb(0xdc, 0x26, 0x26),
        _ => BORDER,
    };
    // Peek at hover state from last frame to pick the fill.
    let id = ui.next_auto_id();
    let hovered = ui.ctx().read_response(id).is_some_and(|r| r.hovered());
    let btn = Button::new(RichText::new(text).color(fg).strong())
        .fill(if hovered { hovered_fill } else { fill })
        .stroke(stroke)
        .corner_radius(CornerRadius::same(RADIUS))
        .min_size(Vec2::new(0.0, 34.0));
    ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Full-width variant of [`button`].
pub fn wide_button(ui: &mut Ui, text: &str, variant: Variant) -> Response {
    let width = ui.available_width();
    ui.scope(|ui| {
        ui.set_min_width(width);
        ui.style_mut().spacing.button_padding.x = 0.0;
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Center), |ui| {
            button(ui, text, variant)
        })
        .inner
    })
    .inner
}

/// Square, borderless icon button with a tooltip.
pub fn icon_button(ui: &mut Ui, icon: &str, tooltip: &str) -> Response {
    let id = ui.next_auto_id();
    let hovered = ui.ctx().read_response(id).is_some_and(|r| r.hovered());
    let btn = Button::new(RichText::new(icon).size(14.0).color(if hovered { FG } else { MUTED }))
        .fill(if hovered { BORDER } else { Color32::TRANSPARENT })
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::splat(28.0));
    ui.add(btn)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

pub fn input(ui: &mut Ui, text: &mut String, hint: &str, password: bool) -> Response {
    ui.add(
        TextEdit::singleline(text)
            .hint_text(RichText::new(hint).color(SUBTLE))
            .password(password)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(10, 8)),
    )
}

pub fn multiline(ui: &mut Ui, text: &mut String, hint: &str) -> Response {
    ui.add(
        TextEdit::multiline(text)
            .hint_text(RichText::new(hint).color(SUBTLE))
            .desired_width(f32::INFINITY)
            .desired_rows(3)
            .margin(Margin::symmetric(10, 8)),
    )
}

pub fn label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(12.5).color(MUTED).strong());
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(MUTED)
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::symmetric(12, 10))
}
