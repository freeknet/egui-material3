// ============================================================================
// Module:       field_focus_rings (integration test)
// Description:  The theme's opt-in focus rings on fields, selects and sliders.
//
// Dependencies: egui, egui_material3
// ============================================================================

//! `MaterialTheme::focus_rings` draws the 3 dp `secondary` focus ring
//! round a text field, select, number field or slider holding keyboard
//! focus, and nothing when it is off (Compose's default).

use egui::epaint::{ClippedShape, Shape as PaintShape};
use egui::{Event, Key, Modifiers, Pos2, Rect};
use egui_material3::paint::FOCUS_RING_WIDTH;
use egui_material3::tokens::ColorRole;
use egui_material3::{
    MaterialInput, MaterialNumberField, MaterialSelect, MaterialSlider, MaterialTheme,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Which control the frame draws.
#[derive(Clone, Copy, Debug)]
enum Control {
    Input,
    Select,
    Number,
    Slider,
}

fn draw(ui: &mut egui::Ui, control: Control) {
    match control {
        Control::Input => {
            let mut text = String::from("text");
            ui.add(MaterialInput::outlined(&mut text).width(200.0));
        }
        Control::Select => {
            let mut index = Some(0);
            ui.add(
                MaterialSelect::new(&mut index)
                    .option(0, "One")
                    .option(1, "Two")
                    .width(200.0),
            );
        }
        Control::Number => {
            let mut value = 3.0_f64;
            ui.add(MaterialNumberField::new(&mut value).width(120.0));
        }
        Control::Slider => {
            let mut value = 0.5_f32;
            ui.add(
                MaterialSlider::new(&mut value, 0.0..=1.0)
                    .width(200.0)
                    .accessible_label("Level"),
            );
        }
    }
}

/// The shapes drawn once `control` has taken focus with Tab.
fn focused_shapes(control: Control, rings: bool) -> Vec<ClippedShape> {
    let ctx = egui::Context::default();
    MaterialTheme::set(&ctx, MaterialTheme::baseline(false).with_focus_rings(rings));
    let tab = Event::Key {
        key: Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let mut shapes = Vec::new();
    for (time, events) in [
        (0.0, vec![]),
        (0.1, vec![tab]),
        (0.2, vec![]),
        (0.3, vec![]),
    ] {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(400.0, 200.0))),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(8.0);
                draw(ui, control);
            });
        });
        output.textures_delta.clear();
        shapes = output.shapes;
    }
    shapes
}

fn ring_strokes(shapes: &[ClippedShape], color: egui::Color32) -> usize {
    fn walk(shape: &PaintShape, color: egui::Color32, count: &mut usize) {
        match shape {
            PaintShape::Vec(inner) => inner.iter().for_each(|s| walk(s, color, count)),
            PaintShape::Rect(rect) => {
                if (rect.stroke.width - FOCUS_RING_WIDTH).abs() < 0.01 && rect.stroke.color == color
                {
                    *count += 1;
                }
            }
            PaintShape::Noop
            | PaintShape::Clear(_)
            | PaintShape::Circle(_)
            | PaintShape::Ellipse(_)
            | PaintShape::LineSegment { .. }
            | PaintShape::Path(_)
            | PaintShape::Text(_)
            | PaintShape::Mesh(_)
            | PaintShape::QuadraticBezier(_)
            | PaintShape::CubicBezier(_)
            | PaintShape::Band(_)
            | PaintShape::Callback(_) => {}
        }
    }
    let mut count = 0;
    for clipped in shapes {
        walk(&clipped.shape, color, &mut count);
    }
    count
}

#[test]
fn focused_fields_draw_a_ring_only_when_the_theme_asks() -> TestResult {
    let secondary = MaterialTheme::baseline(false).color(ColorRole::Secondary);
    for control in [
        Control::Input,
        Control::Select,
        Control::Number,
        Control::Slider,
    ] {
        assert_eq!(
            ring_strokes(&focused_shapes(control, true), secondary),
            1,
            "{control:?} with focus rings on draws one ring"
        );
        assert_eq!(
            ring_strokes(&focused_shapes(control, false), secondary),
            0,
            "{control:?} keeps Compose's ringless focus by default"
        );
    }
    Ok(())
}
