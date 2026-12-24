//! Search + entry list.

use super::widgets::{self, Variant};
use super::{App, Screen, edit::EditState, theme::*};
use eframe::egui::{
    self, Align, Align2, CornerRadius, FontId, Layout, RichText, Sense, Stroke, StrokeKind, UiBuilder, vec2,
};
use std::time::Instant;

enum RowAction {
    Copy(i64),
    Reveal(i64),
    Edit(i64),
}

impl App {
    pub(super) fn list_ui(&mut self, ui: &mut egui::Ui) {
        let search = widgets::input(ui, &mut self.search, "🔍  Ara…", false);
        if self.focus_search {
            search.request_focus();
            self.focus_search = false;
        }
        if search.changed() {
            self.revealed = None;
            self.refresh();
        }
        // Enter in the search box copies the first result.
        if search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(first) = self.entries.first() {
                let id = first.id;
                self.copy_secret(id);
            }
            search.request_focus();
        }
        ui.add_space(4.0);

        let footer_h = 34.0 + 12.0;
        let list_h = (ui.available_height() - footer_h).max(0.0);
        let mut action = None;

        ui.allocate_ui(vec2(ui.available_width(), list_h), |ui| {
            if self.entries.is_empty() {
                ui.add_space(48.0);
                ui.vertical_centered(|ui| {
                    let (title, hint) = if self.search.trim().is_empty() {
                        ("Henüz kayıt yok", "İlk şifreni eklemek için aşağıdaki butonu kullan.")
                    } else {
                        ("Sonuç bulunamadı", "Farklı bir arama dene.")
                    };
                    ui.label(RichText::new(title).strong());
                    ui.label(widgets::muted(hint).size(12.5));
                });
                ui.allocate_space(ui.available_size());
                return;
            }
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for i in 0..self.entries.len() {
                    if let Some(a) = self.entry_row(ui, i) {
                        action = Some(a);
                    }
                }
            });
        });

        ui.add_space(8.0);
        if widgets::wide_button(ui, "+  Yeni kayıt", Variant::Primary).clicked() {
            self.screen = Screen::Edit(EditState::new());
        }

        match action {
            Some(RowAction::Copy(id)) => self.copy_secret(id),
            Some(RowAction::Reveal(id)) => self.reveal_secret(id),
            Some(RowAction::Edit(id)) => {
                self.revealed = None;
                self.screen = Screen::Edit(EditState::load(self, id));
            }
            None => {}
        }
    }

    fn entry_row(&self, ui: &mut egui::Ui, index: usize) -> Option<RowAction> {
        let entry = &self.entries[index];
        let revealed = self.revealed.as_ref().filter(|r| r.id == entry.id);
        let height = if revealed.is_some() { 82.0 } else { 52.0 };

        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
        let hovered = ui.rect_contains_pointer(rect);
        ui.painter().rect(
            rect,
            CornerRadius::same(RADIUS),
            if hovered { CARD_HOVER } else { CARD },
            Stroke::new(1.0, if hovered { INPUT_BORDER } else { BORDER }),
            StrokeKind::Inside,
        );
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let mut action = resp.clicked().then_some(RowAction::Copy(entry.id));

        // Avatar with the first letter, Toolbox style.
        let avatar = egui::Rect::from_center_size(egui::pos2(rect.left() + 26.0, rect.top() + 26.0), vec2(30.0, 30.0));
        ui.painter().rect_filled(avatar, CornerRadius::same(7), BORDER);
        let letter: String = entry.name.chars().next().unwrap_or('?').to_uppercase().collect();
        ui.painter().text(
            avatar.center(),
            Align2::CENTER_CENTER,
            letter,
            FontId::proportional(14.0),
            FG,
        );

        let content = egui::Rect::from_min_max(
            egui::pos2(avatar.right() + 10.0, rect.top() + 8.0),
            egui::pos2(rect.right() - 8.0, rect.bottom() - 8.0),
        );
        ui.scope_builder(
            UiBuilder::new().max_rect(content).layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(36.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add_space(1.0);
                        ui.add(
                            egui::Label::new(RichText::new(&entry.name).strong())
                                .truncate()
                                .selectable(false),
                        );
                        let user = if entry.username.is_empty() {
                            "—"
                        } else {
                            entry.username.as_str()
                        };
                        ui.add(
                            egui::Label::new(widgets::muted(user).size(12.0))
                                .truncate()
                                .selectable(false),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        if widgets::icon_button(ui, "✏", "Düzenle").clicked() {
                            action = Some(RowAction::Edit(entry.id));
                        }
                        let eye = if revealed.is_some() { "Gizle" } else { "Göster" };
                        if widgets::icon_button(ui, "👁", eye).clicked() {
                            action = Some(RowAction::Reveal(entry.id));
                        }
                        if widgets::icon_button(ui, "🗐", "Kopyala").clicked() {
                            action = Some(RowAction::Copy(entry.id));
                        }
                    });
                });
                if let Some(r) = revealed {
                    let left = r.until.saturating_duration_since(Instant::now()).as_secs() + 1;
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(RichText::new(r.secret.as_str()).monospace().color(FG))
                                .truncate()
                                .selectable(false),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(format!("{left} sn")).size(11.0).color(SUBTLE));
                        });
                    });
                }
            },
        );
        action
    }
}
