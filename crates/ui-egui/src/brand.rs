//! The header's PWDS Strike Launcher brand mark, in the style chosen in Settings > Appearance.

use egui::{Color32, Rect, Ui, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};

use crate::theme::{self, Tokens};

/// How the PWDS Strike logo is drawn in the header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogoStyle {
    /// The wordmark in monochrome ink with the PWDS emblem.
    Wordmark,
    /// The full wordmark in PWDS orange.
    AccentWordmark,
    /// The PWDS emblem alone.
    Mark,
    /// The PWDS emblem on a subtle ring.
    AccentMark,
    /// The PWDS emblem on an accent tile.
    Tile,
    /// The PWDS emblem with PWDS in orange and STRIKE in high-contrast ink.
    #[default]
    #[serde(other)]
    AccentA,
}

impl LogoStyle {
    pub const ALL: [Self; 6] = [Self::AccentA, Self::Wordmark, Self::AccentWordmark, Self::Mark, Self::AccentMark, Self::Tile];

    pub fn label(self) -> &'static str {
        match self {
            Self::Wordmark => tl!("Wordmark"),
            Self::AccentA => tl!("Wordmark, accent mark"),
            Self::AccentWordmark => tl!("Accent wordmark"),
            Self::Mark => tl!("Emblem mark"),
            Self::AccentMark => tl!("Accent emblem"),
            Self::Tile => tl!("Emblem on accent"),
        }
    }

    fn has_letters(self) -> bool {
        matches!(self, Self::Wordmark | Self::AccentA | Self::AccentWordmark)
    }
}

/// PWDS brand colours calibrated to WCAG AA contrast in both dark and light header chrome.
const BRAND_ORANGE_DARK: Color32 = Color32::from_rgb(0xf9, 0x73, 0x16);
const BRAND_ORANGE_LIGHT: Color32 = Color32::from_rgb(0xc2, 0x41, 0x0c);
const BRAND_TILE_BG: Color32 = Color32::from_rgb(0xf9, 0x73, 0x16);
const BRAND_BLACK: Color32 = Color32::from_rgb(0x12, 0x12, 0x12);
const BRAND_WHITE: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
/// Native aspect ratio of `assets/branding/PWDS-logo-mask.png` (`300 x 129`).
const MARK_ASPECT: f32 = 300.0 / 129.0;

/// Whether the white logo stands out more than the black one on `back`.
fn white_on(back: Color32) -> bool {
    let rgba = |c: Color32| craft_theme::Rgba(c.to_srgba_unmultiplied());
    craft_theme::contrast_ratio(rgba(BRAND_WHITE), rgba(back)) >= craft_theme::contrast_ratio(rgba(BRAND_BLACK), rgba(back))
}

/// Fits a `MARK_ASPECT` emblem cleanly inside `bounds` without distortion.
fn fit_mark(bounds: Rect) -> Rect {
    let w = bounds.width().min(bounds.height() * MARK_ASPECT);
    let h = w / MARK_ASPECT;
    Rect::from_center_size(bounds.center(), vec2(w, h))
}

/// The wordmark's height in the header, and the side of the square the emblem alone is drawn in.
const WORDMARK_H: f32 = 20.0;
pub(crate) const MARK: f32 = 30.0;
/// The share of the accent tile / ring inner box that the emblem takes.
const TILE_MARK: f32 = 0.78;

/// The room `style` takes. `compact` is the narrow header, where every style is the emblem alone.
pub(crate) fn size(style: LogoStyle, compact: bool) -> Vec2 {
    if style.has_letters() && !compact { vec2(WORDMARK_H * crate::icons::ARTCRAFT_LOGO_ASPECT, WORDMARK_H) } else { Vec2::splat(MARK) }
}

/// Paints `style` into `rect`, which is [`size`] for the same `style` and `compact`.
pub(crate) fn paint(ui: &Ui, style: LogoStyle, compact: bool, rect: Rect, t: &Tokens) {
    let letters = style.has_letters() && !compact;
    let dark_header = white_on(t.top_bar);
    let mono = if dark_header { BRAND_WHITE } else { BRAND_BLACK };
    let brand_orange = if dark_header { BRAND_ORANGE_DARK } else { BRAND_ORANGE_LIGHT };
    let (mark_tint, accent, text) = match style {
        LogoStyle::Wordmark => (mono, mono, mono),
        LogoStyle::AccentA => (brand_orange, brand_orange, mono),
        LogoStyle::AccentWordmark => (brand_orange, brand_orange, brand_orange),
        LogoStyle::Mark => (mono, mono, mono),
        LogoStyle::AccentMark => (brand_orange, brand_orange, brand_orange),
        LogoStyle::Tile => (Color32::BLACK, Color32::BLACK, Color32::BLACK),
    };
    if letters {
        let icon_h = (rect.height() * 0.78).clamp(11.0, 17.0);
        let icon_w = icon_h * MARK_ASPECT;
        let icon_rect = Rect::from_min_size(pos2(rect.left(), rect.center().y - icon_h / 2.0), vec2(icon_w, icon_h));
        egui::Image::new(crate::icons::artcraft_mark()).tint(mark_tint).paint_at(ui, icon_rect);

        let mut job = egui::text::LayoutJob::default();
        let font_size = (rect.height() * 0.76).clamp(10.5, 15.5);
        let fmt_pwds =
            egui::TextFormat { font_id: egui::FontId::new(font_size, theme::bold()), color: accent, extra_letter_spacing: 0.7, ..Default::default() };
        let fmt_strike =
            egui::TextFormat { font_id: egui::FontId::new(font_size, theme::bold()), color: text, extra_letter_spacing: 0.9, ..Default::default() };
        job.append("PWDS ", 0.0, fmt_pwds);
        job.append("STRIKE", 0.0, fmt_strike);
        let galley = ui.painter().layout_job(job);
        let text_pos = pos2(icon_rect.right() + 8.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley, text);
        return;
    }
    let rounding = (rect.width() * 0.24).round();
    let room = match style {
        LogoStyle::Tile => {
            ui.painter().rect_filled(rect, rounding, BRAND_TILE_BG);
            fit_mark(Rect::from_center_size(rect.center(), rect.size() * TILE_MARK))
        }
        LogoStyle::AccentMark => {
            let wash = theme::tint(brand_orange, if dark_header { 0.14 } else { 0.10 });
            ui.painter().rect(
                rect,
                rounding,
                wash,
                egui::Stroke::new(1.5, brand_orange),
                egui::StrokeKind::Inside,
            );
            fit_mark(Rect::from_center_size(rect.center(), rect.size() * TILE_MARK))
        }
        _ => fit_mark(rect),
    };
    egui::Image::new(crate::icons::artcraft_mark()).tint(mark_tint).paint_at(ui, room);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The mono logo is white on a dark header and black on a light one, whatever the theme.
    #[test]
    fn the_mono_logo_stands_out_on_the_header() {
        for palette in crate::theme::Palette::ALL {
            assert!(white_on(crate::theme::Tokens::of(palette, true).top_bar), "{palette:?} dark");
            assert!(!white_on(crate::theme::Tokens::of(palette, false).top_bar), "{palette:?} light");
        }
    }

    #[test]
    fn the_narrow_header_draws_every_style_as_a_square_no_wider_than_the_wordmark() {
        let wordmark = size(LogoStyle::Wordmark, false);
        for style in LogoStyle::ALL {
            let narrow = size(style, true);
            assert!((narrow.x - narrow.y).abs() < f32::EPSILON && narrow.x < wordmark.x, "{style:?}");
            assert!(size(style, false).x <= wordmark.x, "{style:?}");
        }
    }
}
