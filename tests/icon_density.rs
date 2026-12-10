// ============================================================================
// Module:       icon_density (integration test)
// Description:  Field, select and search icons follow the theme density.
//
// Dependencies: egui; egui_kittest; egui_material3; support
// ============================================================================

//! The leading and trailing icons of text fields, selects and search bars
//! are 24 dp at the default density, 20 dp from `-1` to `-3` and 18 dp at
//! `-4` and `-5` (`Density::icon_size`), and a size set on the widget wins.
//! Menu items are covered by a unit test in `src/menu.rs`.

mod support;

use std::cell::RefCell;

use egui::epaint::Shape;
use egui_kittest::Harness;
use egui_material3::material_symbol::material_symbol_text;
use egui_material3::search::MaterialSearch;
use egui_material3::{Density, MaterialInput, MaterialSelect, MaterialTheme};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SIZE: egui::Vec2 = egui::vec2(360.0, 200.0);

/// The densities checked, with the icon size each should give.
const CASES: [(i8, f32); 5] = [(0, 24.0), (-1, 20.0), (-2, 20.0), (-4, 18.0), (-5, 18.0)];

fn theme(density: i8) -> MaterialTheme {
    // The type scale must not change the icons: density is the layout knob.
    MaterialTheme::baseline(false)
        .with_density(Density::new(density))
        .with_type_scale(0.875)
}

/// The font sizes of every painted Material Symbol `name`.
fn symbol_sizes(harness: &mut Harness<'_>, name: &str) -> Vec<f32> {
    fn collect(shape: &Shape, text: &str, out: &mut Vec<f32>) {
        if let Shape::Text(t) = shape {
            if t.galley.job.text == text {
                out.extend(t.galley.job.sections.first().map(|s| s.format.font_id.size));
            }
        } else if let Shape::Vec(shapes) = shape {
            shapes.iter().for_each(|s| collect(s, text, out));
        }
    }
    let text = material_symbol_text(name);
    let mut out = Vec::new();
    for clipped in &harness.output().shapes {
        collect(&clipped.shape, &text, &mut out);
    }
    out
}

fn assert_sizes(sizes: &[f32], want: f32, count: usize, what: &str) {
    assert_eq!(
        sizes.len(),
        count,
        "{what}: {count} icon(s) painted: {sizes:?}"
    );
    assert!(
        sizes.iter().all(|s| (s - want).abs() < 0.01),
        "{what}: icons are {want} dp, got {sizes:?}"
    );
}

#[test]
fn text_field_icons_follow_the_density() -> TestResult {
    for (density, want) in CASES {
        let text = RefCell::new(String::from("Track"));
        let mut harness = support::harness_for(theme(density), SIZE, |ui| {
            let mut text = text.borrow_mut();
            ui.add(
                MaterialInput::filled(&mut text)
                    .label("Name")
                    .leading_icon("search")
                    .trailing_icon("close"),
            );
        });
        harness.run();
        let what = format!("text field at density {density}");
        assert_sizes(&symbol_sizes(&mut harness, "search"), want, 1, &what);
        assert_sizes(&symbol_sizes(&mut harness, "close"), want, 1, &what);
    }
    Ok(())
}

#[test]
fn select_icons_follow_the_density() -> TestResult {
    for (density, want) in CASES {
        let selected = RefCell::new(Some(0));
        let mut harness = support::harness_for(theme(density), SIZE, |ui| {
            let mut selected = selected.borrow_mut();
            ui.add(
                MaterialSelect::new(&mut selected)
                    .label("Fruit")
                    .option(0, "Apple")
                    .leading_icon("search")
                    .trailing_icon("close")
                    .width(240.0),
            );
        });
        harness.run();
        let what = format!("select at density {density}");
        assert_sizes(&symbol_sizes(&mut harness, "search"), want, 1, &what);
        assert_sizes(&symbol_sizes(&mut harness, "close"), want, 1, &what);
    }
    Ok(())
}

#[test]
fn compact_select_has_dense_icons() -> TestResult {
    let selected = RefCell::new(Some(0));
    let mut harness = support::harness_for(theme(0), SIZE, |ui| {
        let mut selected = selected.borrow_mut();
        ui.add(
            MaterialSelect::new(&mut selected)
                .option(0, "Apple")
                .leading_icon("search")
                .compact(true),
        );
    });
    harness.run();
    let sizes = symbol_sizes(&mut harness, "search");
    assert_sizes(&sizes, 20.0, 1, "a compact select (32 dp, as at -3)");
    Ok(())
}

#[test]
fn search_icons_follow_the_density() -> TestResult {
    for (density, want) in CASES {
        let query = RefCell::new(String::new());
        let mut harness = support::harness_for(theme(density), SIZE, |ui| {
            let mut query = query.borrow_mut();
            MaterialSearch::new("search", &mut query)
                .trailing_icon("mic", "Voice search")
                .show(ui);
        });
        harness.run();
        let what = format!("search bar at density {density}");
        assert_sizes(&symbol_sizes(&mut harness, "search"), want, 1, &what);
        assert_sizes(&symbol_sizes(&mut harness, "mic"), want, 1, &what);
    }
    Ok(())
}

#[test]
fn an_explicit_icon_size_wins() -> TestResult {
    for (name, base) in support::themes() {
        let text = RefCell::new(String::new());
        let selected = RefCell::new(Some(0));
        let query = RefCell::new(String::new());
        let dense = base.with_density(Density::new(-4));
        let mut harness = support::harness_for(dense, egui::vec2(360.0, 400.0), |ui| {
            let mut text = text.borrow_mut();
            ui.add(
                MaterialInput::filled(&mut text)
                    .label("Name")
                    .leading_icon("search")
                    .icon_size(24.0),
            );
            let mut selected = selected.borrow_mut();
            ui.add(
                MaterialSelect::new(&mut selected)
                    .option(0, "Apple")
                    .leading_icon("search")
                    .icon_size(24.0)
                    .width(240.0),
            );
            let mut query = query.borrow_mut();
            MaterialSearch::new("search", &mut query)
                .icon_size(24.0)
                .show(ui);
        });
        harness.run();
        let sizes = symbol_sizes(&mut harness, "search");
        let what = format!("{name}: field, select and search with icon_size(24) at -4");
        assert_sizes(&sizes, 24.0, 3, &what);
    }
    Ok(())
}
