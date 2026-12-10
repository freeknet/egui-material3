// ============================================================================
// Module:       glyphs
// Description:  Vector drawings of the glyphs widgets pick for themselves.
//
// Dependencies: egui; crate::icon
// ============================================================================

//! Vector drawings of the glyphs widgets pick for themselves.
//!
//! A submenu arrow, an expand chevron or a close button is part of a
//! widget, not an icon its caller asked for, so it must not depend on an
//! icon font being installed. Drawn from the Material Symbols font, it
//! falls back to the app's `Proportional` family, where an app with its own
//! icon font in the Private Use Area (Lucide, say) gets an unrelated icon
//! at the same codepoint. These are drawn as paths instead, on the
//! Material Symbols 24-unit grid (outlined, weight 400), so they look the
//! same with or without the font.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};

use crate::icon::{paint_icon, Icon, SymbolOptions};

/// A glyph a widget draws for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Glyph {
    /// `close`: an X.
    Close,
    /// `chevron_right`; mirrored, `chevron_left`.
    ChevronRight,
    /// `expand_more`: a chevron pointing down.
    ExpandMore,
    /// `expand_less`: a chevron pointing up.
    ExpandLess,
    /// `arrow_right`: a small filled triangle pointing right; mirrored,
    /// `arrow_left`.
    ArrowRight,
    /// `arrow_back`: an arrow pointing left (the start edge).
    ArrowBack,
    /// `more_vert`: three dots in a column.
    MoreVert,
}

/// The stroke width of the outlined glyphs at weight 400: 2 units of 24.
const STROKE_UNITS: f32 = 2.0;

/// Paints `glyph` in the square centred in `rect`, in `color`, flipped
/// left to right when `mirrored`.
pub(crate) fn paint(painter: &Painter, rect: Rect, glyph: Glyph, color: Color32, mirrored: bool) {
    let side = rect.width().min(rect.height());
    let square = Rect::from_center_size(rect.center(), egui::Vec2::splat(side));
    let at = |x: f32, y: f32| {
        let x = if mirrored { 24.0 - x } else { x };
        Pos2::new(
            square.min.x + side * x / 24.0,
            square.min.y + side * y / 24.0,
        )
    };
    let stroke = Stroke::new(side * STROKE_UNITS / 24.0, color);
    match glyph {
        Glyph::Close => {
            painter.line_segment([at(5.7, 5.7), at(18.3, 18.3)], stroke);
            painter.line_segment([at(18.3, 5.7), at(5.7, 18.3)], stroke);
        }
        Glyph::ChevronRight => {
            painter.add(Shape::line(
                vec![at(9.4, 6.0), at(15.4, 12.0), at(9.4, 18.0)],
                stroke,
            ));
        }
        Glyph::ExpandMore => {
            painter.add(Shape::line(
                vec![at(6.0, 9.4), at(12.0, 15.4), at(18.0, 9.4)],
                stroke,
            ));
        }
        Glyph::ExpandLess => {
            painter.add(Shape::line(
                vec![at(6.0, 14.6), at(12.0, 8.6), at(18.0, 14.6)],
                stroke,
            ));
        }
        Glyph::ArrowRight => {
            painter.add(Shape::convex_polygon(
                vec![at(10.0, 7.0), at(15.0, 12.0), at(10.0, 17.0)],
                color,
                Stroke::NONE,
            ));
        }
        Glyph::ArrowBack => {
            painter.line_segment([at(20.0, 12.0), at(5.0, 12.0)], stroke);
            painter.add(Shape::line(
                vec![at(12.0, 5.0), at(5.0, 12.0), at(12.0, 19.0)],
                stroke,
            ));
        }
        Glyph::MoreVert => {
            for y in [6.0, 12.0, 18.0] {
                painter.circle_filled(at(12.0, y), side * 2.0 / 24.0, color);
            }
        }
    }
}

/// What an icon slot shows: a caller's icon, or a glyph the widget chose.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Mark<'a> {
    /// An icon the caller gave.
    Icon(&'a Icon),
    /// A glyph the widget draws for itself.
    Glyph(Glyph),
}

impl<'a> From<&'a Icon> for Mark<'a> {
    fn from(icon: &'a Icon) -> Self {
        Mark::Icon(icon)
    }
}

impl From<Glyph> for Mark<'_> {
    fn from(glyph: Glyph) -> Self {
        Mark::Glyph(glyph)
    }
}

/// Paints `mark` into `rect` in `tint`: an icon with `options`, or a glyph.
pub(crate) fn paint_mark(
    painter: &Painter,
    rect: Rect,
    mark: Mark<'_>,
    options: &SymbolOptions,
    tint: Color32,
) {
    match mark {
        Mark::Icon(icon) => paint_icon(painter, rect, icon, options, tint),
        Mark::Glyph(glyph) => paint(painter, rect, glyph, tint, options.mirrored),
    }
}
