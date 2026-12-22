// ============================================================================
// Module:       icon_centring (integration test)
// Description:  Icons sit in the middle of their slots with the real fonts.
//
// Dependencies: egui, egui_material3
// ============================================================================

//! Icons are centred in their slots, and a selected navigation icon is
//! filled, with the bundled fonts installed.
//!
//! The other widget tests do not load Material Symbols, so they cannot see
//! where its glyphs land. egui sets a fallback glyph on the baseline of the
//! family's first face, which put every symbol drawn in the text family
//! about 4 dp above the middle of its slot.

use egui::epaint::{Shape, TextShape};
use egui::{pos2, vec2, FontFamily, Pos2, Rect, Ui};
use egui_material3::fonts::{install_outlined, symbol_family, SymbolStyle, SYMBOL_WEIGHT};
use egui_material3::material_symbol::get_material_symbol;
use egui_material3::{
    IconButtonShape, ListItem, MaterialButton, MaterialIconButton, MaterialList, MaterialSwitch,
    MaterialTheme, NavigationItem, NavigationRail,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// How far from the middle an icon's ink may be: a symbol need not be drawn
/// exactly in the middle of its em square, and text is
/// placed on whole pixels.
const SLACK: f32 = 1.0;

/// Draws `app` with the bundled fonts and returns the text it painted.
fn texts(app: &mut dyn FnMut(&mut Ui)) -> Vec<TextShape> {
    let ctx = egui::Context::default();
    install_outlined(&ctx);
    MaterialTheme::set(&ctx, MaterialTheme::baseline(false));
    let mut texts = Vec::new();
    // The fonts are in force from the second frame, and the third is past
    // the first step of every spring.
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| app(ui));
        output.textures_delta.clear();
        texts = output
            .shapes
            .into_iter()
            .filter_map(|clipped| {
                if let Shape::Text(text) = clipped.shape {
                    Some(text)
                } else {
                    None
                }
            })
            .collect();
    }
    texts
}

/// The painted text that is the symbol `name` alone.
fn symbol<'a>(texts: &'a [TextShape], name: &str) -> Result<&'a TextShape, String> {
    let glyph = get_material_symbol(name).ok_or_else(|| format!("no symbol {name}"))?;
    texts
        .iter()
        .find(|text| text.galley.text() == glyph.to_string())
        .ok_or_else(|| format!("{name} was not painted"))
}

/// The middle of what `text` puts on the screen.
fn ink(text: &TextShape) -> Pos2 {
    text.galley
        .mesh_bounds
        .translate(text.pos.to_vec2())
        .center()
}

/// Fails unless the symbol `name` is centred on `slot`, vertically.
fn assert_centred(texts: &[TextShape], name: &str, slot: f32, what: &str) -> TestResult {
    let at = ink(symbol(texts, name)?).y;
    assert!(
        (at - slot).abs() <= SLACK,
        "{what}: the icon's middle is at {at}, its slot's at {slot}"
    );
    Ok(())
}

#[test]
fn a_rail_icon_is_centred_in_its_indicator() -> TestResult {
    let mut selected = 0;
    let mut top = 0.0;
    let painted = texts(&mut |ui| {
        let rail = NavigationRail::new(&mut selected)
            .item(NavigationItem::new("dashboard", "Map"))
            .item(NavigationItem::new("circle", "Files"));
        top = ui.add(rail).rect.top();
    });
    // NavigationRailCollapsedTokens.TopSpace 44, then a 64 dp item holding a
    // 32 dp indicator, a 4 dp gap and a LabelMedium line of 16.
    let item = top + 44.0;
    let indicator = item + (64.0 - (32.0 + 4.0 + 16.0)) / 2.0 + 16.0;
    assert_centred(&painted, "dashboard", indicator, "navigation rail")
}

#[test]
fn a_selected_navigation_icon_is_the_filled_face() -> TestResult {
    let mut selected = 0;
    let painted = texts(&mut |ui| {
        let rail = NavigationRail::new(&mut selected)
            .item(NavigationItem::new("dashboard", "Map"))
            .item(NavigationItem::new("circle", "Files"));
        ui.add(rail);
    });
    let family = |name: &str| -> Result<Option<FontFamily>, String> {
        let text = symbol(&painted, name)?;
        let section = text.galley.job.sections.first();
        Ok(section.map(|section| section.format.font_id.family.clone()))
    };
    let face = |filled| Some(symbol_family(SymbolStyle::Outlined, filled, SYMBOL_WEIGHT));
    assert_eq!(family("dashboard")?, face(true), "selected");
    assert_eq!(family("circle")?, face(false), "not selected");
    Ok(())
}

#[test]
fn a_list_icon_is_centred_in_its_row() -> TestResult {
    let mut row = Rect::NOTHING;
    let painted = texts(&mut |ui| {
        let item = ListItem::new("Row")
            .leading_icon("circle")
            .trailing_icon("dashboard");
        row = ui.add(MaterialList::new().dividers(false).item(item)).rect;
    });
    assert_centred(&painted, "circle", row.center().y, "leading icon")?;
    assert_centred(&painted, "dashboard", row.center().y, "trailing icon")
}

#[test]
fn a_button_icon_is_centred_on_its_label() -> TestResult {
    let mut button = Rect::NOTHING;
    let painted = texts(&mut |ui| {
        button = ui
            .add(MaterialButton::filled("Add").leading_icon("circle"))
            .rect;
    });
    assert_centred(&painted, "circle", button.center().y, "button")
}

#[test]
fn a_switch_icon_is_centred_on_its_thumb() -> TestResult {
    let circle = get_material_symbol("circle").ok_or("no circle")?;
    let mut on = true;
    let mut switch = Rect::NOTHING;
    let painted = texts(&mut |ui| {
        switch = ui
            .add(MaterialSwitch::new(&mut on).selected_icon(circle))
            .rect;
    });
    assert_centred(&painted, "circle", switch.center().y, "switch")
}

#[test]
fn an_icon_button_is_still_centred() -> TestResult {
    let mut button = Rect::NOTHING;
    let painted = texts(&mut |ui| {
        let icon = MaterialIconButton::standard("circle").shape(IconButtonShape::Round);
        button = ui.add(icon).rect;
    });
    assert_centred(&painted, "circle", button.center().y, "icon button")
}

#[test]
fn a_symbol_found_only_as_a_fallback_is_centred() -> TestResult {
    // An app that adds the font to `Proportional` alone: there is no symbol
    // family, so the glyph is laid out on a line of the text font.
    let ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::default();
    egui_material3::fonts::add_material_fonts_outlined(&mut fonts);
    fonts
        .families
        .retain(|family, _| !matches!(family, FontFamily::Name(_)));
    ctx.set_fonts(fonts);
    let middle = pos2(100.0, 100.0);
    let mut found = None;
    for _ in 0..2 {
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let slot = Rect::from_center_size(middle, vec2(24.0, 24.0));
            ui.put(slot, egui_material3::icon::MaterialIcon::new("circle"));
        });
        output.textures_delta.clear();
        found = output.shapes.into_iter().find_map(|clipped| {
            if let Shape::Text(text) = clipped.shape {
                Some(ink(&text))
            } else {
                None
            }
        });
    }
    let at = found.ok_or("nothing was painted")?;
    assert!(at.distance(middle) <= SLACK, "painted at {at:?}");
    Ok(())
}
