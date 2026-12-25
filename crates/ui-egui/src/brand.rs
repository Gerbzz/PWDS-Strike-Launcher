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

/// PWDS brand colours: vibrant PWDS orange plus high-contrast dark/light ink.
const BRAND_ORANGE: Color32 = Color32::from_rgb(0xf9, 0x73, 0x16);
const BRAND_BLACK: Color32 = Color32::from_rgb(0x0b, 0x0b, 0x0c);
const BRAND_WHITE: Color32 = Color32::from_rgb(0xf2, 0xf1, 0xee);

/// Whether the white logo stands out more than the black one on `back`.
fn white_on(back: Color32) -> bool {
    let rgba = |c: Color32| craft_theme::Rgba(c.to_srgba_unmultiplied());
    craft_theme::contrast_ratio(rgba(BRAND_WHITE), rgba(back)) >= craft_theme::contrast_ratio(rgba(BRAND_BLACK), rgba(back))
}

/// The wordmark's height in the header, and the side of the square the emblem alone is drawn in.
const WORDMARK_H: f32 = 18.0;
pub(crate) const MARK: f32 = 28.0;
/// The share of the accent tile's side that the emblem takes.
const TILE_MARK: f32 = 0.8;

/// The room `style` takes. `compact` is the narrow header, where every style is the emblem alone.
pub(crate) fn size(style: LogoStyle, compact: bool) -> Vec2 {
    if style.has_letters() && !compact { vec2(WORDMARK_H * crate::icons::ARTCRAFT_LOGO_ASPECT, WORDMARK_H) } else { Vec2::splat(MARK) }
}

/// Paints `style` into `rect`, which is [`size`] for the same `style` and `compact`.
pub(crate) fn paint(ui: &Ui, style: LogoStyle, compact: bool, rect: Rect, t: &Tokens) {
    let letters = style.has_letters() && !compact;
    let white = white_on(t.top_bar);
    let mono = if white { BRAND_WHITE } else { BRAND_BLACK };
    let (accent, text) = match style {
        LogoStyle::Wordmark => (mono, mono),
        LogoStyle::AccentA => (BRAND_ORANGE, mono),
        LogoStyle::AccentWordmark | LogoStyle::AccentMark => (BRAND_ORANGE, BRAND_ORANGE),
        LogoStyle::Mark => (mono, mono),
        LogoStyle::Tile => (BRAND_WHITE, BRAND_WHITE),
    };
    if letters {
        let icon_side = rect.height().min(20.0);
        let icon_rect = Rect::from_min_size(pos2(rect.left(), rect.center().y - icon_side / 2.0), Vec2::splat(icon_side));
        egui::Image::new(crate::icons::artcraft_mark()).paint_at(ui, icon_rect);

        let mut job = egui::text::LayoutJob::default();
        let font_size = (rect.height() * 0.82).clamp(11.0, 16.0);
        let fmt_pwds =
            egui::TextFormat { font_id: egui::FontId::new(font_size, theme::bold()), color: accent, extra_letter_spacing: 0.6, ..Default::default() };
        let fmt_strike =
            egui::TextFormat { font_id: egui::FontId::new(font_size, theme::bold()), color: text, extra_letter_spacing: 0.8, ..Default::default() };
        job.append("PWDS ", 0.0, fmt_pwds);
        job.append("STRIKE", 0.0, fmt_strike);
        let galley = ui.painter().layout_job(job);
        let text_pos = pos2(icon_rect.right() + 7.0, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley, text);
        return;
    }
    let mut room = rect;
    if style == LogoStyle::Tile {
        ui.painter().rect_filled(rect, (rect.width() * 0.21).round(), BRAND_ORANGE);
        room = Rect::from_center_size(rect.center(), rect.size() * TILE_MARK);
    }
    egui::Image::new(crate::icons::artcraft_mark()).paint_at(ui, room);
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
