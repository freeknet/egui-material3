// ============================================================================
// Module:       expansion (integration test)
// Description:  The collapsible section: header size, toggling, AccessKit.
//
// Dependencies: egui, egui_kittest, egui_material3
// ============================================================================

//! `MaterialExpansion`: the header follows the theme density, a click or
//! Enter toggles the body, and AccessKit reports a button with its
//! expanded state.

mod support;

use std::cell::Cell;

use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_material3::{Density, MaterialExpansion, MaterialTheme};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn the_header_follows_the_theme_density() -> TestResult {
    for (steps, height) in [(0_i8, 48.0_f32), (-3, 36.0), (-4, 32.0), (-5, 28.0)] {
        let theme = MaterialTheme::baseline(false).with_density(Density::new(steps));
        let mut harness = support::harness_for(theme, egui::vec2(300.0, 200.0), |ui| {
            MaterialExpansion::new("section", "Section").show(ui, |ui| ui.label("Body"));
        });
        harness.run();
        let got = harness.get_by_label("Section").rect().height();
        assert!(
            (got - height).abs() < 0.5,
            "density {steps}: a {height} dp header, got {got}"
        );
    }
    Ok(())
}

#[test]
fn clicking_or_enter_toggles_the_body() -> TestResult {
    let shown = Cell::new(false);
    let mut harness = support::harness_for(
        MaterialTheme::baseline(false),
        egui::vec2(300.0, 200.0),
        |ui| {
            let response =
                MaterialExpansion::new("section", "Section").show(ui, |ui| ui.label("Body"));
            shown.set(response.body.is_some());
        },
    );
    harness.run();
    let header = harness.get_by_label("Section");
    assert_eq!(header.accesskit_node().role(), Role::Button, "a button");
    assert_eq!(
        header.accesskit_node().data().is_expanded(),
        Some(false),
        "reported closed"
    );
    assert!(!shown.get(), "closed by default");

    header.click();
    harness.run();
    assert!(shown.get(), "a click opens it");
    assert_eq!(
        harness
            .get_by_label("Section")
            .accesskit_node()
            .data()
            .is_expanded(),
        Some(true),
        "reported open"
    );
    assert!(
        harness.query_by_label("Body").is_some(),
        "the body is drawn"
    );

    harness.get_by_label("Section").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    harness.run();
    assert!(!shown.get(), "Enter closes it again");
    Ok(())
}

#[test]
fn default_open_starts_open() -> TestResult {
    for (name, theme) in support::themes() {
        let shown = Cell::new(false);
        let mut harness = support::harness_for(theme, egui::vec2(300.0, 200.0), |ui| {
            let response = MaterialExpansion::new("open", "Open")
                .default_open(true)
                .supporting_text("Already showing")
                .show(ui, |ui| ui.label("Body"));
            shown.set(response.open && response.body.is_some());
        });
        harness.run();
        assert!(shown.get(), "{name}: default_open shows the body at once");
    }
    Ok(())
}
