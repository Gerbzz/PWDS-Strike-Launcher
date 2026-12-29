//! What a catalogue page shows around its listing, the same on every page (Apps, Nightly, Fonts,
//! Extensions): the removable filter chips under the toolbar, and what stands in for the listing
//! when there is nothing to list ([`empty`], [`empty_with_action`]), when it is still loading
//! ([`loading`]) or when it could not be loaded ([`error`]). A page supplies only the text and
//! acts on the click.
//!
//! Invariants: colours come only from [`Tokens`]; the stand-ins are centred in the page's column,
//! under the same clear space.

use egui::{RichText, Ui, vec2};

use crate::theme::Tokens;
use crate::theme_shape as shape;
use crate::widgets;

/// Clear space above a stand-in for the listing.
const STAND_IN_TOP: f32 = 44.0;

/// One active filter as a removable chip: `text` and a Lucide `x` icon. Returns whether it was
/// pressed, which removes the filter.
pub(crate) fn chip(ui: &mut Ui, text: &str) -> bool {
    let t = Tokens::get(ui.ctx());
    let ink = t.ink_on(t.control);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), egui::FontId::proportional(12.0), ink);
    let icon_side = 12.0;
    let pad_x = 10.0;
    let gap = 6.0;
    let h = crate::density::sized(ui, 28.0);
    let size = vec2(pad_x + galley.size().x + gap + icon_side + pad_x, h);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let fill = if resp.hovered() { t.hover_on(t.control) } else { t.control };
    let stroke = if resp.hovered() { t.hover_border } else { t.line };
    ui.painter().rect(rect, shape::corner(t.shape.control, rect), fill, egui::Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
    let label_pos = egui::pos2(rect.left() + pad_x, rect.center().y - galley.size().y / 2.0);
    let label_color = t.ink_on(fill);
    ui.painter().galley_with_override_text_color(label_pos, galley, label_color);
    let x_center = egui::pos2(rect.right() - pad_x - icon_side / 2.0, rect.center().y);
    let r = 3.5;
    let x_stroke = egui::Stroke::new(1.35, t.muted_on(fill));
    ui.painter().line_segment([x_center + vec2(-r, -r), x_center + vec2(r, r)], x_stroke);
    ui.painter().line_segment([x_center + vec2(r, -r), x_center + vec2(-r, r)], x_stroke);
    widgets::paint_focus(ui, &resp, &t);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{text} ×")));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// The link after the chips that removes every filter. Returns whether it was pressed.
pub(crate) fn clear_all(ui: &mut Ui) -> bool {
    ui.link(tl!("Clear all")).clicked()
}

/// What a page shows when nothing matches: icon, heading, optional helper, and optional recovery CTA.
pub(crate) fn empty_with_action(ui: &mut Ui, title: &str, helper: &str, action: Option<&str>) -> bool {
    let t = Tokens::get(ui.ctx());
    let mut clicked = false;
    ui.add_space(STAND_IN_TOP);
    ui.vertical_centered(|ui| {
        if let Some(icon) = crate::icons::glyph("search") {
            let (slot, _) = ui.allocate_exact_size(vec2(44.0, 44.0), egui::Sense::hover());
            ui.painter().rect(slot, shape::corner(t.shape.panel, slot), t.sunken, t.hairline(), egui::StrokeKind::Inside);
            let inner = egui::Rect::from_center_size(slot.center(), vec2(20.0, 20.0));
            egui::Image::new(icon).tint(t.muted).paint_at(ui, inner);
            ui.add_space(12.0);
        }
        ui.label(widgets::heading(title, 16.0, t.ink_strong));
        if !helper.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(helper).size(13.0).color(t.muted));
        }
        if let Some(label) = action {
            ui.add_space(14.0);
            clicked = widgets::button(ui, label, widgets::Kind::Primary, 0.0).clicked();
        }
    });
    clicked
}

/// What a page shows when nothing matches: `text`, centred with clear typography.
pub(crate) fn empty(ui: &mut Ui, text: &str) {
    empty_with_action(ui, text, "", None);
}

/// What a page shows while its listing loads.
pub(crate) fn loading(ui: &mut Ui) {
    ui.add_space(STAND_IN_TOP);
    ui.vertical_centered(|ui| {
        crate::widgets::busy_spinner(ui, None, None);
    });
}

/// What a page shows when its listing could not be loaded: `message` (when there is one) and a
/// Retry button. Returns whether Retry was pressed.
pub(crate) fn error(ui: &mut Ui, message: Option<&str>) -> bool {
    let t = Tokens::get(ui.ctx());
    ui.add_space(STAND_IN_TOP);
    ui.vertical_centered(|ui| {
        if let Some(message) = message {
            ui.label(RichText::new(message).color(t.muted));
            ui.add_space(8.0);
        }
        widgets::button(ui, tl!("Retry"), widgets::Kind::Secondary, 0.0).clicked()
    })
    .inner
}
