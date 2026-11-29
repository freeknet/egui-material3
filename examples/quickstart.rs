//! Minimal egui-material3 app. This is the "Quick start" code from the README.
//!
//! ```sh
//! cargo run --example quickstart
//! ```

use eframe::egui;
use egui_material3::{
    theme::{
        apply_theme, load_fonts, load_themes, setup_local_fonts_from_bytes, setup_local_theme,
        ThemeMode,
    },
    MaterialButton, MaterialCheckbox, MaterialChip, MaterialSlider, MaterialSwitch,
};

fn main() -> eframe::Result {
    eframe::run_native(
        "egui-material3 quick start",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 320.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            // 1. Register the Material Symbols icon font (used for icon names like "add").
            setup_local_fonts_from_bytes(
                "MaterialSymbolsOutlined",
                include_bytes!("../resources/MaterialSymbolsOutlined[FILL,GRAD,opsz,wght].ttf"),
            );
            // 2. Pick a theme exported from the Material Theme Builder (None = built-in default).
            setup_local_theme(None);
            // 3. Install fonts and theme into egui.
            load_fonts(&cc.egui_ctx);
            load_themes();
            apply_theme(&cc.egui_ctx, None::<fn() -> ThemeMode>);
            Ok(Box::<App>::default())
        }),
    )
}

#[derive(Default)]
struct App {
    notifications: bool,
    dark_mode: bool,
    volume: f32,
    starred: bool,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Settings");
            ui.add_space(8.0);

            ui.add(MaterialCheckbox::new(
                &mut self.notifications,
                "Email notifications",
            ));
            if ui
                .add(MaterialSwitch::new(&mut self.dark_mode).text("Dark mode"))
                .changed()
            {
                let mode = if self.dark_mode {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                };
                egui_material3::theme::set_theme_mode(mode);
                apply_theme(ctx, None::<fn() -> ThemeMode>);
            }
            ui.add(MaterialSlider::new(&mut self.volume, 0.0..=100.0).text("Volume"));
            ui.add(MaterialChip::filter("Starred only", &mut self.starred));

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui
                    .add(MaterialButton::filled("Save").leading_icon("check"))
                    .clicked()
                {
                    println!("saved");
                }
                ui.add(MaterialButton::outlined("Cancel"));
            });
        });
    }
}
