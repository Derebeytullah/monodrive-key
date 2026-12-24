//! Add / edit form with the password generator.

use super::widgets::{self, Variant};
use super::{App, Screen, theme::*};
use crate::crypto;
use crate::db::NewEntry;
use crate::generator::{self, Options};
use eframe::egui::{self, Align, Layout, RichText};
use zeroize::Zeroizing;

pub struct EditState {
    id: Option<i64>,
    name: String,
    username: String,
    /// Empty while editing means "keep the stored password".
    password: Zeroizing<String>,
    notes: Zeroizing<String>,
    show_generator: bool,
    gen_opts: Options,
    gen_preview: Zeroizing<String>,
    confirm_delete: bool,
    error: Option<String>,
    focused_once: bool,
}

impl EditState {
    pub fn new() -> Self {
        Self {
            id: None,
            name: String::new(),
            username: String::new(),
            password: Zeroizing::default(),
            notes: Zeroizing::default(),
            show_generator: false,
            gen_opts: Options::default(),
            gen_preview: Zeroizing::default(),
            confirm_delete: false,
            error: None,
            focused_once: false,
        }
    }

    pub fn load(app: &App, id: i64) -> Self {
        let mut s = Self::new();
        s.id = Some(id);
        if let Some(e) = app.entries.iter().find(|e| e.id == id) {
            s.name = e.name.clone();
            s.username = e.username.clone();
        }
        if let (Some(key), Ok(Some(blob))) = (app.key.as_ref(), app.vault.notes(id))
            && let Ok(notes) = crypto::decrypt_string(key, &blob)
        {
            s.notes = notes;
        }
        s
    }
}

enum Outcome {
    None,
    Cancel,
    Save,
    Delete,
}

impl App {
    pub(super) fn edit_ui(&mut self, ui: &mut egui::Ui) {
        let Screen::Edit(state) = &mut self.screen else { return };
        let editing = state.id.is_some();
        let mut outcome = Outcome::None;

        ui.horizontal(|ui| {
            if widgets::icon_button(ui, "⏴", "Geri (Esc)").clicked() {
                outcome = Outcome::Cancel;
            }
            ui.label(
                RichText::new(if editing { "Kaydı düzenle" } else { "Yeni kayıt" })
                    .strong()
                    .size(15.0),
            );
        });
        ui.add_space(6.0);

        let footer_h = 34.0 + 16.0;
        let form_h = (ui.available_height() - footer_h).max(0.0);
        ui.allocate_ui(egui::vec2(ui.available_width(), form_h), |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;

                widgets::label(ui, "Ad");
                let name = widgets::input(ui, &mut state.name, "ör. GitHub", false);
                if !state.focused_once {
                    name.request_focus();
                    state.focused_once = true;
                }
                ui.add_space(4.0);

                widgets::label(ui, "Kullanıcı adı / e-posta");
                widgets::input(ui, &mut state.username, "opsiyonel", false);
                ui.add_space(4.0);

                widgets::label(ui, "Şifre");
                ui.horizontal(|ui| {
                    let w = ui.available_width() - 36.0;
                    let hint = if editing {
                        "Değiştirmek istemiyorsan boş bırak"
                    } else {
                        "Şifre"
                    };
                    ui.allocate_ui(egui::vec2(w, 34.0), |ui| {
                        widgets::input(ui, &mut state.password, hint, true);
                    });
                    if widgets::icon_button(ui, "🎲", "Şifre üret").clicked() {
                        state.show_generator = !state.show_generator;
                        if state.show_generator {
                            state.gen_preview = generator::generate(state.gen_opts);
                        }
                    }
                });

                if state.show_generator {
                    generator_panel(ui, state);
                }
                ui.add_space(4.0);

                widgets::label(ui, "Notlar");
                widgets::multiline(ui, &mut state.notes, "opsiyonel · şifreli saklanır");

                if let Some(err) = &state.error {
                    ui.label(RichText::new(err).color(DESTRUCTIVE).size(12.5));
                }
            });
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if state.confirm_delete {
                ui.label(RichText::new("Silinsin mi?").color(DESTRUCTIVE).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::button(ui, "Sil", Variant::Destructive).clicked() {
                        outcome = Outcome::Delete;
                    }
                    if widgets::button(ui, "Vazgeç", Variant::Outline).clicked() {
                        state.confirm_delete = false;
                    }
                });
                return;
            }
            if editing
                && widgets::button(ui, "Sil", Variant::Ghost)
                    .on_hover_text("Kaydı sil")
                    .clicked()
            {
                state.confirm_delete = true;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::button(ui, "Kaydet", Variant::Primary).clicked() {
                    outcome = Outcome::Save;
                }
                if widgets::button(ui, "İptal", Variant::Outline).clicked() {
                    outcome = Outcome::Cancel;
                }
            });
        });

        if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) {
            outcome = Outcome::Save;
        }

        match outcome {
            Outcome::None => {}
            Outcome::Cancel => self.back_to_list(),
            Outcome::Save => self.save_entry(),
            Outcome::Delete => self.delete_entry(),
        }
    }

    fn back_to_list(&mut self) {
        self.screen = Screen::List;
        self.focus_search = true;
        self.refresh();
    }

    fn save_entry(&mut self) {
        let (Screen::Edit(state), Some(key)) = (&mut self.screen, self.key.as_ref()) else {
            return;
        };
        let name = state.name.trim();
        if name.is_empty() {
            state.error = Some("Ad boş olamaz.".into());
            return;
        }
        if state.id.is_none() && state.password.is_empty() {
            state.error = Some("Şifre boş olamaz.".into());
            return;
        }
        let secret = (!state.password.is_empty()).then(|| crypto::encrypt(key, state.password.as_bytes()));
        let notes = (!state.notes.trim().is_empty()).then(|| crypto::encrypt(key, state.notes.as_bytes()));
        let username = state.username.trim();

        let result = match state.id {
            Some(id) => self.vault.update(id, name, username, secret, notes),
            None => self
                .vault
                .insert(NewEntry {
                    name,
                    username,
                    secret: secret.unwrap_or_default(),
                    notes,
                })
                .map(|_| ()),
        };
        match result {
            Ok(()) => {
                self.back_to_list();
                self.toast("Kaydedildi", false);
            }
            Err(e) => self.toast(format!("Kaydedilemedi: {e}"), true),
        }
    }

    fn delete_entry(&mut self) {
        let Screen::Edit(EditState { id: Some(id), .. }) = self.screen else {
            return;
        };
        match self.vault.delete(id) {
            Ok(()) => {
                self.back_to_list();
                self.toast("Silindi", false);
            }
            Err(e) => self.toast(format!("Silinemedi: {e}"), true),
        }
    }
}

fn generator_panel(ui: &mut egui::Ui, state: &mut EditState) {
    widgets::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let w = ui.available_width() - 36.0;
            ui.allocate_ui(egui::vec2(w, 28.0), |ui| {
                ui.add(egui::Label::new(RichText::new(state.gen_preview.as_str()).monospace().size(13.5)).truncate());
            });
            if widgets::icon_button(ui, "⟳", "Yeniden üret").clicked() {
                state.gen_preview = generator::generate(state.gen_opts);
            }
        });

        let before = (
            state.gen_opts.length,
            state.gen_opts.lower,
            state.gen_opts.upper,
            state.gen_opts.digits,
            state.gen_opts.symbols,
        );
        ui.horizontal(|ui| {
            ui.label(widgets::muted("Uzunluk").size(12.5));
            ui.spacing_mut().slider_width = ui.available_width() - 50.0;
            ui.add(egui::Slider::new(&mut state.gen_opts.length, 8..=64));
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut state.gen_opts.upper, "A-Z");
            ui.checkbox(&mut state.gen_opts.lower, "a-z");
            ui.checkbox(&mut state.gen_opts.digits, "0-9");
            ui.checkbox(&mut state.gen_opts.symbols, "!@#");
        });
        let after = (
            state.gen_opts.length,
            state.gen_opts.lower,
            state.gen_opts.upper,
            state.gen_opts.digits,
            state.gen_opts.symbols,
        );
        if before != after {
            state.gen_preview = generator::generate(state.gen_opts);
        }

        if widgets::wide_button(ui, "Bu şifreyi kullan", Variant::Outline).clicked() {
            state.password = std::mem::take(&mut state.gen_preview);
            state.show_generator = false;
        }
    });
}
