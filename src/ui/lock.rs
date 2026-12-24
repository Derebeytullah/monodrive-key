//! First-run PIN setup and the unlock screen.

use super::widgets::{self, Variant};
use super::{App, Screen, theme::*};
use crate::crypto::{self, Key};
use eframe::egui::{self, Align, Layout, RichText, vec2};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const MIN_PIN: usize = 4;
const MAX_PIN: usize = 12;

/// Output of the setup KDF thread: `(salt, verifier, key)`.
type SetupJob = JoinHandle<(Vec<u8>, Vec<u8>, Key)>;

#[derive(Default)]
pub struct SetupState {
    pin: Zeroizing<String>,
    confirm: Zeroizing<String>,
    error: Option<String>,
    job: Option<SetupJob>,
    focused_once: bool,
}

#[derive(Default)]
pub struct LockState {
    pin: Zeroizing<String>,
    error: Option<String>,
    failures: u32,
    retry_at: Option<Instant>,
    job: Option<JoinHandle<Option<Key>>>,
    focused_once: bool,
}

fn sanitize(pin: &mut String) {
    pin.retain(|c| c.is_ascii_digit());
    pin.truncate(MAX_PIN);
}

fn pin_input(ui: &mut egui::Ui, pin: &mut String, hint: &str) -> egui::Response {
    let r = widgets::input(ui, pin, hint, true);
    sanitize(pin);
    r
}

impl App {
    pub(super) fn lock_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(40.0);
        ui.vertical_centered(|ui| {
            ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(64.0, 64.0)));
            ui.label(widgets::muted(concat!("v", env!("CARGO_PKG_VERSION"))).size(11.0));
            ui.add_space(8.0);
        });
        match &self.screen {
            Screen::Setup(_) => self.setup_ui(ui),
            Screen::Locked(_) => self.unlock_ui(ui),
            _ => {}
        }
    }

    fn setup_ui(&mut self, ui: &mut egui::Ui) {
        let Screen::Setup(state) = &mut self.screen else { return };

        if state.job.as_ref().is_some_and(|j| j.is_finished()) {
            let (salt, verifier, key) = state.job.take().unwrap().join().expect("kdf thread");
            match self.vault.set_credentials(&salt, &verifier) {
                Ok(()) => return self.unlocked(key),
                Err(e) => state.error = Some(format!("Kaydedilemedi: {e}")),
            }
        }
        let busy = state.job.is_some();

        ui.vertical_centered(|ui| {
            ui.heading(RichText::new("PIN oluştur").strong());
            ui.label(widgets::muted("Kasanı korumak için 4–12 haneli bir PIN belirle."));
        });
        ui.add_space(16.0);

        widgets::label(ui, "PIN");
        let first = pin_input(ui, &mut state.pin, "••••");
        if !state.focused_once {
            first.request_focus();
            state.focused_once = true;
        }
        ui.add_space(4.0);
        widgets::label(ui, "PIN (tekrar)");
        let second = pin_input(ui, &mut state.confirm, "••••");
        if first.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            second.request_focus();
        }
        let enter = second.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

        if let Some(err) = &state.error {
            ui.label(RichText::new(err).color(DESTRUCTIVE).size(12.5));
        }
        ui.add_space(8.0);

        let clicked = ui
            .add_enabled_ui(!busy, |ui| {
                widgets::wide_button(
                    ui,
                    if busy { "Oluşturuluyor…" } else { "Kasayı oluştur" },
                    Variant::Primary,
                )
            })
            .inner
            .clicked();

        if (clicked || enter) && !busy {
            if state.pin.len() < MIN_PIN {
                state.error = Some(format!("PIN en az {MIN_PIN} haneli olmalı."));
            } else if *state.pin != *state.confirm {
                state.error = Some("PIN'ler eşleşmiyor.".into());
            } else {
                state.error = None;
                let pin = state.pin.clone();
                let ctx = ui.ctx().clone();
                state.job = Some(std::thread::spawn(move || {
                    let salt = crypto::random_salt();
                    let key = crypto::derive_key(&pin, &salt);
                    let verifier = crypto::encrypt(&key, crypto::VERIFIER);
                    ctx.request_repaint();
                    (salt.to_vec(), verifier, key)
                }));
            }
        }
        if busy {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
    }

    fn unlock_ui(&mut self, ui: &mut egui::Ui) {
        let Screen::Locked(state) = &mut self.screen else {
            return;
        };

        if state.job.as_ref().is_some_and(|j| j.is_finished()) {
            match state.job.take().unwrap().join().expect("kdf thread") {
                Some(key) => return self.unlocked(key),
                None => {
                    state.failures += 1;
                    let delay = Duration::from_secs(1 << (state.failures - 1).min(5));
                    state.retry_at = Some(Instant::now() + delay);
                    state.error = Some("PIN yanlış.".into());
                    state.pin.clear();
                    state.focused_once = false;
                }
            }
        }

        let now = Instant::now();
        let wait = state.retry_at.filter(|t| *t > now).map(|t| t - now);
        let busy = state.job.is_some();

        ui.vertical_centered(|ui| {
            ui.heading(RichText::new("Kasa kilitli").strong());
            ui.label(widgets::muted("Devam etmek için PIN'ini gir."));
        });
        ui.add_space(16.0);

        let resp = pin_input(ui, &mut state.pin, "PIN");
        if !state.focused_once && !busy {
            resp.request_focus();
            state.focused_once = true;
        }
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

        if let Some(wait) = wait {
            ui.label(
                RichText::new(format!("Tekrar denemek için {} sn bekle.", wait.as_secs() + 1))
                    .color(DESTRUCTIVE)
                    .size(12.5),
            );
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        } else if let Some(err) = &state.error {
            ui.label(RichText::new(err).color(DESTRUCTIVE).size(12.5));
        }
        ui.add_space(8.0);

        let enabled = !busy && wait.is_none();
        let label = if busy { "Açılıyor…" } else { "Kilidi aç" };
        let clicked = ui
            .add_enabled_ui(enabled, |ui| widgets::wide_button(ui, label, Variant::Primary))
            .inner
            .clicked();

        if (clicked || enter) && enabled && !state.pin.is_empty() {
            let Ok(Some((salt, verifier))) = self.vault.credentials() else {
                return;
            };
            let pin = state.pin.clone();
            let ctx = ui.ctx().clone();
            state.job = Some(std::thread::spawn(move || {
                let key = crypto::derive_key(&pin, &salt);
                let ok = crypto::decrypt(&key, &verifier).is_ok_and(|v| *v == crypto::VERIFIER);
                ctx.request_repaint();
                ok.then_some(key)
            }));
        }

        ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
            ui.add_space(4.0);
            ui.label(RichText::new("Esc ile kapat").size(11.5).color(SUBTLE));
        });
    }
}
