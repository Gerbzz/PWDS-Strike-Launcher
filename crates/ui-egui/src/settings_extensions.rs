//! Settings > Extensions: honest read-only overview of the Extensions directory and navigation
//! links, with zero disabled "coming later" stub controls.

use egui::Ui;

use crate::app::LauncherUi;
use crate::settings_dialog::{ROW_PAD, context_card, note, setting_row};
use crate::settings_general::rows_card;
use crate::widgets::{self, Kind};

impl LauncherUi {
    pub(crate) fn settings_extensions(&mut self, ui: &mut Ui) {
        rows_card(ui, |ui| {
            setting_row(
                ui,
                tl!("Extension directory"),
                tl!("Browse community plugins, themes, and presets directly in the Extensions tab."),
                |ui, _| {
                    if widgets::button(ui, tl!("Open Extensions"), Kind::Primary, 0.0).clicked() {
                        self.nightly.active = false;
                        self.dialog = None;
                        self.set_page(crate::Page::Extensions);
                    }
                },
            );
            ui.add_space(ROW_PAD);
            note(ui, tl!("Extensions open their published project pages for download and verification."));
            ui.add_space(ROW_PAD);
        });
    }

    /// The card beside Extensions: summary and direct links.
    pub(crate) fn settings_extensions_card(&mut self, ui: &mut Ui) {
        context_card(ui, tl!("Extensions"), 0.0, |ui| {
            note(ui, tl!("Browse published extensions from the directory and open their project pages."));
            ui.add_space(10.0);
            if widgets::button(ui, tl!("Open Extensions"), Kind::Secondary, ui.available_width()).clicked() {
                self.nightly.active = false;
                self.dialog = None;
                self.set_page(crate::Page::Extensions);
            }
            ui.add_space(8.0);
            widgets::hud_link(ui, "PWDS Strike on GitHub", artcraft_launcher_core::catalog::GITHUB_URL);
        });
    }
}
