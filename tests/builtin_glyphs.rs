// ============================================================================
// Module:       builtin_glyphs (integration test)
// Description:  Glyphs widgets pick for themselves draw without an icon font.
//
// Dependencies: egui, egui_kittest, egui_material3
// ============================================================================

//! The glyphs a widget picks for itself (a submenu arrow, a tree or list
//! chevron, a close button, the app bar's overflow dots) are drawn as
//! paths, not as Material Symbols codepoints: an app without that font,
//! or with another icon font in the Private Use Area, would otherwise show
//! a wrong icon. The harness here installs no symbol font, as such an app
//! does, and checks that no Private Use Area text is painted where those
//! glyphs go.

mod support;

use egui::epaint::{ClippedShape, Shape as PaintShape};
use egui::{Pos2, Rect, Vec2};
use egui_kittest::kittest::Queryable;
use egui_material3::tokens::LayoutDirection;
use egui_material3::{
    menu_item, BannerExt, MaterialBanner, MaterialDialog, MaterialMenu, MaterialTheme,
    MaterialTopAppBar, MaterialTreeView, TreeViewItem, TreeViewState,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Whether `c` is in the Basic Multilingual Plane's Private Use Area, where
/// Material Symbols (and most other icon fonts) put their glyphs.
fn private_use(c: char) -> bool {
    ('\u{e000}'..='\u{f8ff}').contains(&c)
}

/// The text painted over `rect` that holds a Private Use Area character.
fn icon_font_text_in(shapes: &[ClippedShape], rect: Rect) -> Vec<String> {
    let mut found = Vec::new();
    for clipped in shapes {
        collect_icon_text(&clipped.shape, rect, &mut found);
    }
    found
}

fn collect_icon_text(shape: &PaintShape, rect: Rect, found: &mut Vec<String>) {
    if let PaintShape::Vec(shapes) = shape {
        for shape in shapes {
            collect_icon_text(shape, rect, found);
        }
    } else if let PaintShape::Text(text) = shape {
        let bounds = text.visual_bounding_rect();
        if bounds.intersects(rect) && text.galley.text().chars().any(private_use) {
            found.push(text.galley.text().to_owned());
        }
    }
}

/// The filled paths painted inside `rect`, as their points.
fn filled_paths_in(shapes: &[ClippedShape], rect: Rect) -> Vec<Vec<Pos2>> {
    shapes
        .iter()
        .filter_map(|clipped| {
            if let PaintShape::Path(path) = &clipped.shape {
                let inside = path.points.iter().all(|p| rect.contains(*p));
                (path.closed && inside && path.fill != egui::Color32::TRANSPARENT)
                    .then(|| path.points.clone())
            } else {
                None
            }
        })
        .collect()
}

fn theme(direction: LayoutDirection) -> MaterialTheme {
    MaterialTheme {
        layout_direction: direction,
        ..MaterialTheme::baseline(false)
    }
}

#[test]
fn a_submenu_row_draws_its_arrow_as_a_path() -> TestResult {
    for direction in [LayoutDirection::Ltr, LayoutDirection::Rtl] {
        let harness = support::harness_for(theme(direction), Vec2::new(600.0, 400.0), |ui| {
            let mut open = true;
            MaterialMenu::new(egui::Id::unique("glyph_menu"), &mut open)
                .anchor_rect(Rect::from_min_size(
                    Pos2::new(200.0, 40.0),
                    Vec2::new(80.0, 40.0),
                ))
                .item(menu_item("Share").submenu([menu_item("Email")]))
                .item(menu_item("Delete"))
                .show(ui.ctx());
        });
        let row = harness.get_by_label("Share").rect();
        let shapes = &harness.output().shapes;
        assert_eq!(
            icon_font_text_in(shapes, row),
            Vec::<String>::new(),
            "{direction:?}: the submenu row paints no icon-font text"
        );
        let arrows = filled_paths_in(shapes, row);
        let [arrow] = arrows.as_slice() else {
            return Err(format!("{direction:?}: one filled arrow in the row: {arrows:?}").into());
        };
        let xs = || arrow.iter().map(|p| p.x);
        let (min_x, max_x) = (
            xs().fold(f32::INFINITY, f32::min),
            xs().fold(f32::NEG_INFINITY, f32::max),
        );
        // The apex is the one point at the far end of the triangle.
        let at_max = xs().filter(|x| (x - max_x).abs() < 0.01).count();
        let at_min = xs().filter(|x| (x - min_x).abs() < 0.01).count();
        match direction {
            LayoutDirection::Ltr => {
                assert!(
                    min_x > row.center().x,
                    "LTR: the arrow sits at the end of the row"
                );
                assert_eq!((at_max, at_min), (1, 2), "LTR: it points right");
            }
            LayoutDirection::Rtl => {
                assert!(
                    max_x < row.center().x,
                    "RTL: the arrow sits at the start of the row"
                );
                assert_eq!((at_max, at_min), (2, 1), "RTL: it points left");
            }
        }
    }
    Ok(())
}

#[test]
fn chevrons_close_buttons_and_overflow_paint_no_icon_font_text() -> TestResult {
    for (name, theme) in support::themes() {
        let items =
            vec![TreeViewItem::new("docs", "Documents").child(TreeViewItem::new("cv", "Resume"))];
        let mut state = TreeViewState::new();
        let harness = support::harness_for(theme, Vec2::new(700.0, 700.0), |ui| {
            ui.add(MaterialTreeView::new(&items, &mut state));
            ui.add(
                MaterialTopAppBar::regular("Mail")
                    .max_actions(1)
                    .action("search", "Search", || {})
                    .action("share", "Share", || {}),
            );
            let _ = ui.add_banner(MaterialBanner::new("Update available").dismissible(true));
            let mut open = true;
            MaterialDialog::new(egui::Id::unique("glyph_dialog"), "Settings", &mut open)
                .close_button(true)
                .show(ui.ctx());
        });
        let shapes = &harness.output().shapes;
        for label in ["Documents", "More options", "Dismiss", "Close"] {
            let rect = harness.get_by_label(label).rect();
            assert_eq!(
                icon_font_text_in(shapes, rect),
                Vec::<String>::new(),
                "{name}: {label}: its built-in glyph is a path, not icon-font text"
            );
        }
    }
    Ok(())
}
