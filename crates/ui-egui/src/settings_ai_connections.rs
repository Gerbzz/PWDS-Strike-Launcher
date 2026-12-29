//! Settings > AI connections: read-only inspector of saved connections and per-app routing from
//! the shared store, with the "Credentials & routing" summary card beside it.
//!
//! Invariants: zero dead or disabled "coming later" controls. Every row honestly reflects the
//! read-only shared store without exposing non-functional buttons or dropdowns.

use artcraft_launcher_core::CraftApp;
use artcraft_launcher_core::ai_connections::{AiAppUse, AiConnection};
use egui::{RichText, Ui, vec2};

use crate::app::{Host, LauncherUi};
use crate::settings_dialog::{context_card, note};
use crate::settings_general::{fact, row_divider, rows_card};
use crate::theme::Tokens;
use crate::widgets;

const CONNECTION_ROW_H: f32 = 66.0;
const APP_ROW_H: f32 = 46.0;
/// The flag that shows this page (`AI_CONNECTIONS` in the native crate's `flags.rs`).
const FLAG_KEY: &str = "AI-CONNECTIONS";

/// Honest explanation of the read-only view.
fn read_only_note() -> &'static str {
    tl!("Read-only view of AI provider connections configured inside your PWDS Strike apps.")
}

/// The line under a connection's name: its adapter, where it is, and whether a key is saved.
fn subtitle(c: &AiConnection) -> String {
    let place = match &c.endpoint {
        Some(endpoint) => endpoint.as_str(),
        None if c.local => tl!("On this computer"),
        None => tl!("Online"),
    };
    let mut parts = vec![c.provider.as_str(), place];
    if c.has_key {
        parts.push(tl!("Key saved"));
    }
    parts.join(" · ")
}

/// One saved connection: its name, endpoint facts, and read-only enabled state.
fn connection_row(ui: &mut Ui, index: usize, c: &AiConnection) {
    let t = Tokens::get(ui.ctx());
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), crate::settings_dialog::row_scaled(ui, CONNECTION_ROW_H)), egui::Sense::hover());
    let mut line = ui
        .new_child(egui::UiBuilder::new().id_salt(("ai-connection", index)).max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    line.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.horizontal(|ui| {
            ui.strong(&c.name);
            if c.default {
                ui.add_space(8.0);
                ui.label(RichText::new(tl!("Default")).size(crate::settings_dialog::scaled(ui, 11.0)).color(t.muted));
            }
        });
        ui.label(RichText::new(subtitle(c)).size(crate::settings_dialog::scaled(ui, 12.0)).color(t.muted));
    });
    line.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let (state, ink) = if c.enabled { (tl!("Enabled"), t.good) } else { (tl!("Disabled"), t.muted) };
        widgets::badge(ui, state, ink);
    });
    row_divider(ui, rect.x_range(), rect.top(), rect.bottom());
}

/// One app and the connections it uses, shown as a clean read-only plate.
fn app_row(ui: &mut Ui, app_use: &AiAppUse) {
    let t = Tokens::get(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), crate::settings_dialog::row_scaled(ui, APP_ROW_H)), egui::Sense::hover());
    let mut line = ui
        .new_child(egui::UiBuilder::new().id_salt(("ai-app", &app_use.app)).max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    if let Some(image) = crate::icons::app_image(line.ctx(), &app_use.app, true) {
        line.add(image.fit_to_exact_size(vec2(24.0, 24.0)));
        line.add_space(4.0);
    }
    let name = CraftApp::by_id(&app_use.app).map_or(app_use.app.as_str(), |app| app.name);
    line.label(name);
    line.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        crate::boxes::plate(&t).inner_margin(egui::Margin::symmetric(10, 4)).show(ui, |ui| {
            ui.label(RichText::new(app_use.connections.join(", ")).size(crate::settings_dialog::scaled(ui, 12.0)).color(t.muted));
        });
    });
    row_divider(ui, rect.x_range(), rect.top(), rect.bottom());
}

impl LauncherUi {
    pub(crate) fn settings_ai_connections(&mut self, ui: &mut Ui, host: &mut dyn Host) {
        let t = Tokens::get(ui.ctx());
        let shown = host.ai_connections().unwrap_or_default();
        rows_card(ui, |ui| {
            for (index, connection) in shown.connections.iter().enumerate() {
                connection_row(ui, index, connection);
            }
            if shown.connections.is_empty() {
                ui.add_space(18.0);
                note(ui, tl!("No AI connection is saved yet."));
                ui.add_space(18.0);
            }
        });
        ui.add_space(8.0);
        ui.add(egui::Label::new(RichText::new(read_only_note()).size(crate::settings_dialog::scaled(ui, 12.0)).color(t.muted)).wrap());
        ui.add_space(24.0);
        ui.label(widgets::heading(tl!("Which app uses which"), crate::settings_dialog::scaled(ui, 15.0), t.ink));
        ui.add_space(10.0);
        rows_card(ui, |ui| {
            for app_use in &shown.apps {
                app_row(ui, app_use);
            }
            if shown.apps.is_empty() {
                ui.add_space(18.0);
                note(ui, tl!("No app has chosen a connection of its own."));
                ui.add_space(18.0);
            }
        });
        ui.add_space(8.0);
        note(ui, tl!("Apps without a choice of their own use the default connection."));
        ui.add_space(14.0);
    }

    /// The card beside AI connections: saved key counts, local endpoints, and feature flag info.
    pub(crate) fn settings_ai_connections_card(&mut self, ui: &mut Ui, host: &mut dyn Host) {
        let t = Tokens::get(ui.ctx());
        let shown = host.ai_connections().unwrap_or_default();
        context_card(ui, tl!("Credentials & routing"), 0.0, |ui| {
            let with_key: Vec<&str> = shown.connections.iter().filter(|c| c.has_key).map(|c| c.name.as_str()).collect();
            let keys = if with_key.is_empty() { "0".to_owned() } else { format!("{} ({})", with_key.len(), with_key.join(", ")) };
            fact(ui, tl!("Saved keys"), &keys);
            fact(ui, tl!("Local connections"), &shown.connections.iter().filter(|c| c.local).count().to_string());
            ui.add_space(14.0);
            ui.label(widgets::heading(tl!("Feature flag"), crate::settings_dialog::scaled(ui, 15.0), t.ink));
            ui.add_space(6.0);
            fact(ui, tl!("Flag key"), FLAG_KEY);
            fact(ui, tl!("Default"), tl!("Hidden (off)"));
            note(ui, tl!("This page shows only while the flag is on."));
        });
    }
}
