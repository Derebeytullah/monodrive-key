mod edit;
mod list;
mod lock;
pub mod theme;
mod widgets;

use crate::crypto::{self, Key};
use crate::db::{EntryMeta, Vault};
use crate::platform;
use eframe::egui::{
    self, Align, Color32, CornerRadius, Id, Layout, RichText, Sense, Stroke, StrokeKind, TextureHandle, UiBuilder,
    ViewportCommand, vec2,
};
use sha2::{Digest, Sha256};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use theme::*;
use zeroize::Zeroizing;

pub const LOGO_PNG: &[u8] = include_bytes!("../../assets/logo.png");
pub const WINDOW_SIZE: [f32; 2] = [380.0, 560.0];

const CLIPBOARD_TTL: Duration = Duration::from_secs(30);
const REVEAL_TTL: Duration = Duration::from_secs(10);
const TOAST_TTL: Duration = Duration::from_millis(2500);

enum Screen {
    Setup(lock::SetupState),
    Locked(lock::LockState),
    List,
    Edit(edit::EditState),
}

struct Revealed {
    id: i64,
    secret: Zeroizing<String>,
    until: Instant,
}

struct Toast {
    text: String,
    error: bool,
    until: Instant,
}

/// Owns the clipboard and wipes what we copied once it expires.
struct ClipGuard {
    clipboard: Option<arboard::Clipboard>,
    /// Hash of the copied secret (never the secret itself) and its expiry.
    pending: Option<([u8; 32], Instant)>,
}

impl ClipGuard {
    fn copy(&mut self, text: &str) -> bool {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        let Some(cb) = self.clipboard.as_mut() else {
            return false;
        };
        if cb.set_text(text.to_owned()).is_err() {
            return false;
        }
        self.pending = Some((Sha256::digest(text.as_bytes()).into(), Instant::now() + CLIPBOARD_TTL));
        true
    }

    /// Clears the clipboard if it expired. Returns the remaining time if still pending.
    fn tick(&mut self) -> Option<Duration> {
        let (_, until) = self.pending?;
        let now = Instant::now();
        if now < until {
            return Some(until - now);
        }
        self.clear();
        None
    }

    /// Clears the clipboard, but only if it still holds what we put there.
    fn clear(&mut self) {
        let Some((hash, _)) = self.pending.take() else { return };
        let Some(cb) = self.clipboard.as_mut() else { return };
        if let Ok(current) = cb.get_text() {
            let current = Zeroizing::new(current);
            if <[u8; 32]>::from(Sha256::digest(current.as_bytes())) == hash {
                let _ = cb.clear();
            }
        }
    }
}

pub struct App {
    ctx: egui::Context,
    vault: Vault,
    key: Option<Key>,
    screen: Screen,
    search: String,
    entries: Vec<EntryMeta>,
    revealed: Option<Revealed>,
    clip: ClipGuard,
    toast: Option<Toast>,
    ipc: Receiver<()>,
    logo: TextureHandle,
    placed: bool,
    hidden: bool,
    was_focused: bool,
    focus_search: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, vault: Vault, ipc: Receiver<()>) -> Self {
        theme::apply(&cc.egui_ctx);
        let ipc = crate::single::forward_to_ui(ipc, cc.egui_ctx.clone());

        let img = image::load_from_memory(LOGO_PNG).expect("logo").to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let logo = cc.egui_ctx.load_texture(
            "logo",
            egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()),
            egui::TextureOptions::LINEAR,
        );

        let screen = Self::initial_screen(&vault);
        Self {
            ctx: cc.egui_ctx.clone(),
            vault,
            key: None,
            screen,
            search: String::new(),
            entries: Vec::new(),
            revealed: None,
            clip: ClipGuard {
                clipboard: None,
                pending: None,
            },
            toast: None,
            ipc,
            logo,
            placed: false,
            hidden: false,
            was_focused: false,
            focus_search: false,
        }
    }

    fn initial_screen(vault: &Vault) -> Screen {
        match vault.credentials() {
            Ok(Some(_)) => Screen::Locked(Default::default()),
            _ => Screen::Setup(Default::default()),
        }
    }

    fn toast(&mut self, text: impl Into<String>, error: bool) {
        self.toast = Some(Toast {
            text: text.into(),
            error,
            until: Instant::now() + TOAST_TTL,
        });
    }

    fn unlocked(&mut self, key: Key) {
        self.key = Some(key);
        self.search.clear();
        self.refresh();
        self.screen = Screen::List;
        self.focus_search = true;
    }

    /// Drops the key and every decrypted value.
    fn lock(&mut self) {
        self.key = None;
        self.revealed = None;
        self.entries.clear();
        self.search.clear();
        self.screen = Self::initial_screen(&self.vault);
    }

    fn refresh(&mut self) {
        match self.vault.search(&self.search) {
            Ok(entries) => self.entries = entries,
            Err(e) => self.toast(format!("Veritabanı hatası: {e}"), true),
        }
    }

    fn decrypt_secret(&mut self, id: i64) -> Option<Zeroizing<String>> {
        let key = self.key.as_ref()?;
        let result = self
            .vault
            .secret(id)
            .ok()
            .and_then(|blob| crypto::decrypt_string(key, &blob).ok());
        if result.is_none() {
            self.toast("Şifre çözülemedi", true);
        }
        result
    }

    fn copy_secret(&mut self, id: i64) {
        let Some(secret) = self.decrypt_secret(id) else { return };
        if self.clip.copy(&secret) {
            // Guarantee a wake-up to wipe the clipboard, even while the window is hidden.
            let ctx = self.ctx.clone();
            std::thread::spawn(move || {
                std::thread::sleep(CLIPBOARD_TTL + Duration::from_millis(100));
                ctx.request_repaint();
            });
            self.toast(
                format!("Kopyalandı · {} sn sonra silinecek", CLIPBOARD_TTL.as_secs()),
                false,
            );
        } else {
            self.toast("Panoya erişilemedi", true);
        }
    }

    fn reveal_secret(&mut self, id: i64) {
        if self.revealed.as_ref().is_some_and(|r| r.id == id) {
            self.revealed = None;
            return;
        }
        if let Some(secret) = self.decrypt_secret(id) {
            self.revealed = Some(Revealed {
                id,
                secret,
                until: Instant::now() + REVEAL_TTL,
            });
        }
    }

    /// Closes the panel. If a copied secret is still on the clipboard the process stays
    /// alive (hidden) until it is wiped.
    fn dismiss(&mut self, ctx: &egui::Context) {
        self.lock();
        if self.clip.pending.is_some() {
            self.hidden = true;
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    fn show(&mut self, ctx: &egui::Context) {
        self.hidden = false;
        self.placed = false;
        self.was_focused = false;
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
    }

    fn expire_timers(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let mut next: Option<Duration> = self.clip.tick();

        if self.revealed.as_ref().is_some_and(|r| now >= r.until) {
            self.revealed = None;
        }
        if self.toast.as_ref().is_some_and(|t| now >= t.until) {
            self.toast = None;
        }
        if self.revealed.is_some() {
            // Tick every second for the countdown.
            let second = Duration::from_secs(1);
            next = Some(next.map_or(second, |n| n.min(second)));
        }
        if let Some(t) = &self.toast {
            let d = t.until - now;
            next = Some(next.map_or(d, |n| n.min(d)));
        }
        if let Some(d) = next {
            ctx.request_repaint_after(d);
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let (esc, ctrl_n, ctrl_l) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::N),
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::L),
            )
        });
        let unlocked = self.key.is_some();
        if esc {
            if matches!(self.screen, Screen::Edit(_)) {
                self.screen = Screen::List;
                self.focus_search = true;
            } else {
                self.dismiss(ctx);
            }
        } else if ctrl_l && unlocked {
            self.lock();
        } else if ctrl_n && unlocked && matches!(self.screen, Screen::List) {
            self.screen = Screen::Edit(edit::EditState::new());
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click_and_drag());
        if resp.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(24.0, 24.0)));
                ui.add_space(2.0);
                ui.label(RichText::new("monodrive key").strong().size(14.5));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if widgets::icon_button(ui, "✖", "Kapat (Esc)").clicked() {
                        self.dismiss(ui.ctx());
                    }
                    if self.key.is_some() && widgets::icon_button(ui, "🔒", "Kilitle (Ctrl+L)").clicked() {
                        self.lock();
                    }
                });
            },
        );
        ui.add_space(6.0);
        let y = ui.cursor().top();
        ui.painter()
            .hline(rect.x_range().expand(16.0), y, Stroke::new(1.0, BORDER));
        ui.add_space(12.0);
    }

    fn toast_overlay(&self, ctx: &egui::Context) {
        let Some(toast) = &self.toast else { return };
        egui::Area::new(Id::new("toast"))
            .anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -64.0))
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, if toast.error { DESTRUCTIVE } else { INPUT_BORDER }))
                    .corner_radius(CornerRadius::same(RADIUS))
                    .inner_margin(egui::Margin::symmetric(14, 9))
                    .shadow(egui::Shadow {
                        offset: [0, 4],
                        blur: 16,
                        spread: 0,
                        color: Color32::from_black_alpha(120),
                    })
                    .show(ui, |ui| {
                        let icon = if toast.error { "⚠" } else { "✔" };
                        let color = if toast.error { DESTRUCTIVE } else { SUCCESS };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(icon).color(color));
                            ui.label(RichText::new(&toast.text).size(12.5));
                        });
                    });
            });
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        while self.ipc.try_recv().is_ok() {
            if self.hidden {
                self.show(ctx);
            } else {
                self.dismiss(ctx);
            }
        }

        if !self.placed {
            if let Some(window) = frame.winit_window() {
                platform::place_bottom_right(window);
            }
            self.placed = true;
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }

        if self.hidden {
            match self.clip.tick() {
                Some(remaining) => ctx.request_repaint_after(remaining),
                None => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.expire_timers(&ctx);
        self.handle_shortcuts(&ctx);

        // Toolbox-like: close when the user clicks elsewhere.
        match ctx.input(|i| i.viewport().focused) {
            Some(true) => self.was_focused = true,
            Some(false) if self.was_focused && !self.hidden => {
                self.was_focused = false;
                self.dismiss(&ctx);
            }
            _ => {}
        }

        let full = ui.max_rect();
        ui.painter().rect(
            full.shrink(0.5),
            CornerRadius::same(WINDOW_RADIUS),
            BG,
            Stroke::new(1.0, BORDER),
            StrokeKind::Inside,
        );

        let inner = full.shrink2(vec2(16.0, 12.0));
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            self.header(ui);
            match &mut self.screen {
                Screen::Setup(_) | Screen::Locked(_) => self.lock_ui(ui),
                Screen::List => self.list_ui(ui),
                Screen::Edit(_) => self.edit_ui(ui),
            }
        });

        self.toast_overlay(&ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.lock();
        self.clip.clear();
    }
}
