// ============================================================================
// Module:       screenshots (example)
// Description:  Renders the README's scenes and writes them to docs/images/.
//
// Dependencies: eframe, egui, egui_material3, serde_json, image
// ============================================================================

//! Regenerates the images used in the README (`docs/images/*.png`).
//!
//! ```sh
//! cargo run --example screenshots
//! ```
//!
//! Each scene is rendered in its own window size, captured with
//! `ViewportCommand::Screenshot`, and written to `docs/images/`. The app exits
//! when every scene has been saved.
//!
//! Text is set in the bundled Roboto and icons in the bundled Material Symbols,
//! both installed by `fonts::install`, so the images do not depend on the
//! machine's fonts. Each scene gets its own theme through
//! `apply_theme_context`, so the scenes do not share state.
//!
//! Environment variables:
//! - `SCREENSHOT_SCALE`: physical pixels per egui point (default `2.0`).
//! - `SCREENSHOT_ONLY`: comma-separated scene names to render (default: all).

use eframe::egui::{self, Color32, Vec2};
use egui_material3::{
    fonts,
    theme::{apply_theme_context, MaterialThemeContext, MaterialThemeFile, ThemeMode},
    *,
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

const OUT_DIR: &str = "docs/images";

/// Frames to wait (after the window reached its size) before capturing.
const SETTLE_FRAMES: u32 = 12;

#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Hero,
    Buttons,
    Selection,
    Chips,
    TextFields,
    Cards,
    Lists,
    DataTable,
    Navigation,
    Feedback,
    Dialog,
    TreeView,
    Timeline,
    ThemeTile,
}

struct Shot {
    file: String,
    scene: Scene,
    size: [f32; 2],
    mode: ThemeMode,
    /// Theme JSON contents. `None` keeps the default theme.
    theme: Option<String>,
}

fn shots() -> Vec<Shot> {
    let default_theme = std::fs::read_to_string("resources/material-theme1.json").ok();
    let mut v = Vec::new();
    let mut add = |file: &str, scene, size, mode, theme: Option<String>| {
        v.push(Shot {
            file: file.to_owned(),
            scene,
            size,
            mode,
            theme,
        })
    };
    let t = || default_theme.clone();
    add(
        "hero-light",
        Scene::Hero,
        [1040.0, 640.0],
        ThemeMode::Light,
        t(),
    );
    add(
        "hero-dark",
        Scene::Hero,
        [1040.0, 640.0],
        ThemeMode::Dark,
        t(),
    );
    add(
        "buttons",
        Scene::Buttons,
        [720.0, 340.0],
        ThemeMode::Light,
        t(),
    );
    add(
        "selection",
        Scene::Selection,
        [720.0, 290.0],
        ThemeMode::Light,
        t(),
    );
    add("chips", Scene::Chips, [720.0, 190.0], ThemeMode::Light, t());
    add(
        "text-fields",
        Scene::TextFields,
        [720.0, 280.0],
        ThemeMode::Light,
        t(),
    );
    add("cards", Scene::Cards, [880.0, 320.0], ThemeMode::Light, t());
    add("lists", Scene::Lists, [580.0, 340.0], ThemeMode::Light, t());
    add(
        "data-table",
        Scene::DataTable,
        [720.0, 340.0],
        ThemeMode::Light,
        t(),
    );
    add(
        "navigation",
        Scene::Navigation,
        [720.0, 340.0],
        ThemeMode::Light,
        t(),
    );
    add(
        "feedback",
        Scene::Feedback,
        [720.0, 172.0],
        ThemeMode::Light,
        t(),
    );
    add(
        "dialog",
        Scene::Dialog,
        [720.0, 400.0],
        ThemeMode::Dark,
        t(),
    );
    add(
        "tree-view",
        Scene::TreeView,
        [420.0, 330.0],
        ThemeMode::Light,
        t(),
    );
    add(
        "timeline",
        Scene::Timeline,
        [720.0, 236.0],
        ThemeMode::Light,
        t(),
    );

    // Theme tiles, stitched into themes.png afterwards: three bundled themes in
    // light mode on the top row, three others in dark mode below.
    let tiles = [
        (1, ThemeMode::Light),
        (3, ThemeMode::Light),
        (5, ThemeMode::Light),
        (2, ThemeMode::Dark),
        (6, ThemeMode::Dark),
        (7, ThemeMode::Dark),
    ];
    for (n, (i, mode)) in tiles.into_iter().enumerate() {
        let path = format!("resources/material-theme{i}.json");
        if let Ok(json) = std::fs::read_to_string(&path) {
            let file = format!("theme-tile-{}", n + 1);
            add(&file, Scene::ThemeTile, [300.0, 200.0], mode, Some(json));
        }
    }

    if let Ok(only) = std::env::var("SCREENSHOT_ONLY") {
        let names: Vec<&str> = only.split(',').map(str::trim).collect();
        v.retain(|s| names.iter().any(|n| s.file.starts_with(n)));
    }
    v
}

fn main() -> eframe::Result {
    if let Err(err) = std::fs::create_dir_all(OUT_DIR) {
        eprintln!("cannot create {OUT_DIR}: {err}");
        return Ok(());
    }
    let scale: f32 = std::env::var("SCREENSHOT_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2.0);

    eframe::run_native(
        "egui-material3 screenshots",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([640.0, 480.0])
                .with_position([0.0, 0.0])
                .with_decorations(false)
                .with_resizable(true),
            ..Default::default()
        },
        Box::new(move |cc| {
            // Roboto, Material Symbols and the type scale.
            fonts::install(&cc.egui_ctx);
            Ok(Box::new(App::new(scale)))
        }),
    )
}

/// The newest screenshot the integration delivered, if it has not been taken yet.
type Capture = Arc<Mutex<Option<Arc<egui::ColorImage>>>>;

struct App {
    scale: f32,
    shots: Vec<Shot>,
    index: usize,
    frames_at_size: u32,
    frames_total: u32,
    waiting_for_capture: bool,
    capture: Capture,
    applied: Option<usize>,
    s: DemoState,
}

impl App {
    fn new(scale: f32) -> Self {
        Self {
            scale,
            shots: shots(),
            index: 0,
            frames_at_size: 0,
            frames_total: 0,
            waiting_for_capture: false,
            capture: Capture::default(),
            applied: None,
            s: DemoState::default(),
        }
    }

    /// The theme for the current shot: its mode and, if it has one, its Theme Builder file.
    fn apply_shot_theme(&self, ctx: &egui::Context) {
        let Some(shot) = self.shots.get(self.index) else {
            return;
        };
        let mut settings = MaterialThemeContext {
            theme_mode: shot.mode,
            ..MaterialThemeContext::default()
        };
        if let Some(json) = &shot.theme {
            match serde_json::from_str::<MaterialThemeFile>(json) {
                Ok(file) => settings.material_theme = Some(file),
                Err(err) => eprintln!("{}: bad theme file: {err}", shot.file),
            }
        }
        apply_theme_context(ctx, &settings, None::<fn() -> ThemeMode>);
    }
}

impl eframe::App for App {
    /// Drop real mouse/keyboard input so hover and focus states never end up in an image.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        raw_input.events.retain(|e| {
            !matches!(
                e,
                egui::Event::PointerMoved(_)
                    | egui::Event::PointerButton { .. }
                    | egui::Event::MouseWheel { .. }
                    | egui::Event::Key { .. }
                    | egui::Event::Text(_)
            )
        });
        raw_input.events.push(egui::Event::PointerGone);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint();

        let Some(shot) = self.shots.get(self.index) else {
            stitch_theme_tiles();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        let shot_size = Vec2::from(shot.size);
        let scene = shot.scene;

        // Fix the output scale once, before any window sizing happens.
        let native = ctx.input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0));
        let zoom = self.scale / native;
        if (ctx.zoom_factor() - zoom).abs() > f32::EPSILON {
            ctx.set_zoom_factor(zoom);
            return;
        }

        // Apply theme / mode / size once per shot.
        if self.applied != Some(self.index) {
            self.apply_shot_theme(&ctx);
            self.s = DemoState::default();
            // InnerSize is in (zoomed) egui points.
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(shot_size));
            self.applied = Some(self.index);
            self.frames_at_size = 0;
            self.frames_total = 0;
        }

        render_scene(ui, scene, &mut self.s);

        // Wait until the window has the requested size, then a few frames more.
        let current = ctx.content_rect().size();
        let at_size = (current - shot_size).length() < 1.5;
        self.frames_total += 1;
        if at_size {
            self.frames_at_size += 1;
        } else {
            // Window was minimized, resized or not yet applied: ask again and
            // restart the settle count. Never capture at the wrong size.
            self.frames_at_size = 0;
            if self.frames_total.is_multiple_of(30) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(shot_size));
            }
        }

        // Handle the screenshot reply.
        let delivered = self
            .capture
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(image) = delivered {
            let expected = (shot_size * ctx.pixels_per_point()).round();
            let got = Vec2::new(image.width() as f32, image.height() as f32);
            if self.waiting_for_capture && (got - expected).length() > 2.0 {
                // Size changed between request and capture; retry.
                self.waiting_for_capture = false;
                self.frames_at_size = 0;
            } else if self.waiting_for_capture {
                if let Some(shot) = self.shots.get(self.index) {
                    save_png(
                        &image,
                        &PathBuf::from(OUT_DIR).join(format!("{}.png", shot.file)),
                    );
                }
                self.waiting_for_capture = false;
                self.index += 1;
                return;
            }
        }

        if !self.waiting_for_capture && self.frames_at_size >= SETTLE_FRAMES {
            let capture = Arc::clone(&self.capture);
            let repaint = ctx.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |image| {
                    *capture.lock().unwrap_or_else(PoisonError::into_inner) = Some(image);
                    repaint.request_repaint();
                }),
            ));
            self.waiting_for_capture = true;
        }
    }
}

fn save_png(image: &egui::ColorImage, path: &std::path::Path) {
    let [w, h] = image.resolution();
    let bytes: Vec<u8> = image
        .pixels()
        .iter()
        .flat_map(|c| {
            let [r, g, b, _] = c.to_srgba_unmultiplied();
            [r, g, b, 255]
        })
        .collect();
    let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) else {
        eprintln!(
            "{}: the screenshot's pixel buffer does not match {w}x{h}",
            path.display()
        );
        return;
    };
    match img.save(path) {
        Ok(()) => println!("wrote {} ({w}x{h})", path.display()),
        Err(err) => eprintln!("{}: {err}", path.display()),
    }
}

/// Combine `theme-tile-*.png` into a single `themes.png` grid and delete the tiles.
fn stitch_theme_tiles() {
    let mut tiles: Vec<(PathBuf, image::RgbaImage)> = (1..=7)
        .map(|i| PathBuf::from(OUT_DIR).join(format!("theme-tile-{i}.png")))
        .filter_map(|p| image::open(&p).ok().map(|img| (p, img.to_rgba8())))
        .collect();
    if tiles.is_empty() {
        return;
    }
    // Use an even number of tiles so the grid has no hole.
    if tiles.len() > 6 {
        tiles.truncate(6);
    }
    let cols = 3u32;
    let rows = (tiles.len() as u32).div_ceil(cols);
    let Some((_, first)) = tiles.first() else {
        return;
    };
    let (tw, th) = first.dimensions();
    let gap = (tw / 40).max(4);
    let mut out = image::RgbaImage::from_pixel(
        cols * tw + (cols + 1) * gap,
        rows * th + (rows + 1) * gap,
        image::Rgba([0, 0, 0, 0]),
    );
    for (i, (_, tile)) in tiles.iter().enumerate() {
        let x = gap + (i as u32 % cols) * (tw + gap);
        let y = gap + (i as u32 / cols) * (th + gap);
        image::imageops::overlay(&mut out, tile, x as i64, y as i64);
    }
    let path = PathBuf::from(OUT_DIR).join("themes.png");
    match out.save(&path) {
        Ok(()) => println!("wrote {}", path.display()),
        Err(err) => eprintln!("{}: {err}", path.display()),
    }
    for i in 1..=7 {
        let _ = std::fs::remove_file(PathBuf::from(OUT_DIR).join(format!("theme-tile-{i}.png")));
    }
}

// ---------------------------------------------------------------------------
// Scenes
// ---------------------------------------------------------------------------

struct DemoState {
    checks: [bool; 3],
    switches: [bool; 3],
    radio: Option<usize>,
    slider: f32,
    slider2: f32,
    range: RangeValues,
    chips: [bool; 4],
    toggle: bool,
    name: String,
    email: String,
    password: String,
    bio: String,
    select: Option<usize>,
    select2: Option<usize>,
    tab: usize,
    tab2: usize,
    drawer_open: bool,
    dialog_open: bool,
    tree: TreeViewState,
}

impl Default for DemoState {
    fn default() -> Self {
        let mut tree = TreeViewState::new();
        tree.set_expanded("src", true);
        tree.set_expanded("widgets", true);
        Self {
            checks: [true, false, true],
            switches: [true, false, true],
            radio: Some(1),
            slider: 40.0,
            slider2: 70.0,
            range: RangeValues::new(20.0, 75.0),
            chips: [true, false, true, false],
            toggle: true,
            name: "Ada Lovelace".into(),
            email: "ada@example".into(),
            password: "hunter22".into(),
            bio: String::new(),
            select: Some(1),
            select2: None,
            tab: 0,
            tab2: 1,
            drawer_open: true,
            dialog_open: true,
            tree,
        }
    }
}

fn padded(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let fill = ui.visuals().panel_fill;
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(fill).inner_margin(24.0))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
            add(ui)
        });
}

/// The colour of a Material role in this context's theme.
fn role(ui: &egui::Ui, role: ColorRole) -> Color32 {
    MaterialTheme::of(ui.ctx()).color(role)
}

fn caption(ui: &mut egui::Ui, text: &str) {
    let color = role(ui, ColorRole::OnSurfaceVariant);
    ui.label(egui::RichText::new(text).size(13.0).color(color));
}

fn render_scene(ui: &mut egui::Ui, scene: Scene, s: &mut DemoState) {
    match scene {
        Scene::Hero => hero(ui, s),
        Scene::Buttons => padded(ui, |ui| buttons(ui, s)),
        Scene::Selection => padded(ui, |ui| selection(ui, s)),
        Scene::Chips => padded(ui, |ui| chips(ui, s)),
        Scene::TextFields => padded(ui, |ui| text_fields(ui, s)),
        Scene::Cards => padded(ui, cards),
        Scene::Lists => padded(ui, lists),
        Scene::DataTable => padded(ui, data_table_scene),
        Scene::Navigation => navigation(ui, s),
        Scene::Feedback => padded(ui, feedback),
        Scene::Dialog => dialog_scene(ui, s),
        Scene::TreeView => padded(ui, |ui| tree_view_scene(ui, s)),
        Scene::Timeline => padded(ui, timeline_scene),
        Scene::ThemeTile => padded(ui, |ui| theme_tile(ui, s)),
    }
}

/// Icon glyph for painting by hand (e.g. inside a card's media area).
fn ic(name: &str) -> String {
    egui_material3::material_symbol::material_symbol_text(name)
}

fn hero(ui: &mut egui::Ui, s: &mut DemoState) {
    let surface = role(ui, ColorRole::Surface);
    let panel_fill = ui.visuals().panel_fill;
    egui::Panel::top("hero_top")
        .frame(egui::Frame::new().fill(surface))
        .show_separator_line(false)
        .show(ui, |ui| {
            ui.add(
                MaterialTopAppBar::regular("Projects")
                    .id_salt("hero_bar")
                    .navigation_icon("menu", || {})
                    .action_icon("search", || {})
                    .action_icon("notifications", || {})
                    .action_icon("account_circle", || {}),
            );
        });

    permanent_drawer(&mut s.drawer_open)
        .header("Workspace", Some("ada@example.com"))
        .item("Inbox", Some("inbox"), false)
        .item("Projects", Some("folder"), true)
        .item("Starred", Some("star"), false)
        .item("Reports", Some("bar_chart"), false)
        .item("Settings", Some("settings"), false)
        .width(240.0)
        .show(ui);

    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(panel_fill)
                .inner_margin(egui::Margin::symmetric(24, 12)),
        )
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(12.0, 16.0);
            ui.horizontal(|ui| {
                ui.add(MaterialChip::filter("Active", &mut s.chips[0]));
                ui.add(MaterialChip::filter("Archived", &mut s.chips[1]));
                ui.add(MaterialChip::filter("Mine", &mut s.chips[2]));
                ui.add(assist_chip("Due this week").leading_icon("event"));
            });

            ui.horizontal_top(|ui| {
                let projects = [
                    (
                        "Website redesign",
                        "Due Dec 12",
                        "Landing page and checkout",
                        0.68,
                        true,
                    ),
                    (
                        "Mobile app",
                        "Due Jan 30",
                        "Onboarding and offline sync",
                        0.32,
                        false,
                    ),
                ];
                for (title, due, summary, progress, elevated) in projects {
                    let card = if elevated {
                        MaterialCard2::elevated()
                    } else {
                        MaterialCard2::outlined()
                    };
                    ui.add(
                        card.header(title, Some(due))
                            .width(250.0)
                            .content(move |ui| {
                                ui.label(summary);
                                ui.add_space(8.0);
                                ui.add(MaterialProgress::linear().value(progress).width(200.0));
                            })
                            .actions(|ui| {
                                ui.add(MaterialButton::filled_tonal("Open"));
                                ui.add(MaterialButton::text("Details"));
                            }),
                    );
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 10.0;
                    ui.add(MaterialSwitch::new(&mut s.switches[0]).text("Notifications"));
                    ui.add(MaterialSwitch::new(&mut s.switches[1]).text("Auto-archive"));
                    ui.add(MaterialCheckbox::new(&mut s.checks[0], "Show weekends"));
                });
            });

            ui.add(
                data_table()
                    .id(egui::Id::unique("hero_table"))
                    .column("Task", 230.0, false)
                    .column("Owner", 120.0, false)
                    .column("Hours", 100.0, true)
                    .column("Status", 120.0, false)
                    .row(|r| {
                        r.cell("Audit color tokens")
                            .cell("Grace")
                            .cell("6")
                            .cell("Done")
                    })
                    .row(|r| {
                        r.cell("Responsive nav rail")
                            .cell("Alan")
                            .cell("12")
                            .cell("In review")
                            .selected(true)
                    })
                    .row(|r| {
                        r.cell("Checkout form")
                            .cell("Ada")
                            .cell("9")
                            .cell("In progress")
                    })
                    .allow_selection(true),
            );
        });

    egui::Area::new(egui::Id::unique("hero_fab"))
        .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-24.0, -24.0))
        .show(ui.ctx(), |ui| {
            ui.add(
                MaterialFab::primary()
                    .icon("add")
                    .text("New project")
                    .size(FabSize::Extended),
            );
        });
}

fn buttons(ui: &mut egui::Ui, s: &mut DemoState) {
    caption(ui, "Buttons");
    ui.horizontal(|ui| {
        ui.add(MaterialButton::filled("Filled"));
        ui.add(MaterialButton::filled_tonal("Tonal"));
        ui.add(MaterialButton::elevated("Elevated"));
        ui.add(MaterialButton::outlined("Outlined"));
        ui.add(MaterialButton::text("Text"));
    });
    ui.horizontal(|ui| {
        ui.add(MaterialButton::filled("Upload").leading_icon("upload"));
        ui.add(MaterialButton::outlined("Next").trailing_icon("arrow_forward"));
        ui.add(MaterialButton::filled("Disabled").enabled(false));
        ui.add(MaterialButton::filled_tonal("Small").small());
    });
    ui.add_space(4.0);
    ui.columns_const(|[c0, c1]| {
        caption(c0, "Icon buttons");
        c0.horizontal(|ui| {
            ui.add(MaterialIconButton::standard("favorite"));
            ui.add(MaterialIconButton::filled("edit"));
            ui.add(MaterialIconButton::filled_tonal("share"));
            ui.add(MaterialIconButton::outlined("delete"));
            ui.add(MaterialIconButton::toggle("bookmark", &mut s.toggle));
        });
        caption(c1, "Floating action buttons");
        c1.horizontal(|ui| {
            ui.add(MaterialFab::secondary().icon("add").size(FabSize::Small));
            ui.add(MaterialFab::tertiary().icon("navigation"));
            ui.add(
                MaterialFab::primary()
                    .icon("edit")
                    .text("Compose")
                    .size(FabSize::Extended),
            );
        });
    });
}

fn selection(ui: &mut egui::Ui, s: &mut DemoState) {
    ui.columns_const(|[c0, c1, c2]| {
        caption(c0, "Checkbox");
        c0.add(MaterialCheckbox::new(&mut s.checks[0], "Wi-Fi"));
        c0.add(MaterialCheckbox::new(&mut s.checks[1], "Bluetooth"));
        c0.add(MaterialCheckbox::new(&mut s.checks[2], "Some selected").indeterminate(true));

        caption(c1, "Radio");
        c1.add(MaterialRadio::new(&mut s.radio, 0, "Small"));
        c1.add(MaterialRadio::new(&mut s.radio, 1, "Medium"));
        c1.add(MaterialRadio::new(&mut s.radio, 2, "Large"));

        caption(c2, "Switch");
        c2.add(MaterialSwitch::new(&mut s.switches[0]).text("Airplane mode"));
        c2.add(MaterialSwitch::new(&mut s.switches[1]).text("Hotspot"));
        c2.add(
            MaterialSwitch::new(&mut s.switches[2])
                .text("With icons")
                .with_icons('\u{e5ca}', '\u{e5cd}'),
        );
    });
    ui.add_space(4.0);
    ui.columns_const(|[c0, c1, c2]| {
        caption(c0, "Slider");
        c0.add(MaterialSlider::new(&mut s.slider, 0.0..=100.0).width(150.0));
        caption(c1, "Stepped slider");
        c1.add(
            MaterialSlider::new(&mut s.slider2, 0.0..=100.0)
                .step(10.0)
                .width(150.0),
        );
        caption(c2, "Range slider");
        c2.add(MaterialRangeSlider::new(&mut s.range, 0.0..=100.0).width(150.0));
    });
}

fn chips(ui: &mut egui::Ui, s: &mut DemoState) {
    caption(ui, "Filter chips");
    ui.horizontal(|ui| {
        ui.add(MaterialChip::filter("Vegetarian", &mut s.chips[0]));
        ui.add(MaterialChip::filter("Gluten-free", &mut s.chips[1]));
        ui.add(MaterialChip::filter("Spicy", &mut s.chips[2]));
        ui.add(MaterialChip::filter("Under 30 min", &mut s.chips[3]));
    });
    caption(ui, "Assist, input and suggestion chips");
    ui.horizontal(|ui| {
        ui.add(assist_chip("Add to calendar").leading_icon("event"));
        ui.add(assist_chip("Directions").leading_icon("directions"));
        ui.add(input_chip("Ada Lovelace").removable(true));
        ui.add(suggestion_chip("Sounds good"));
    });
}

fn text_fields(ui: &mut egui::Ui, s: &mut DemoState) {
    ui.columns_const(|[c0, c1]| {
        c0.add(
            MaterialInput::filled(&mut s.name)
                .label("Full name")
                .leading_icon("person"),
        );
        c0.add(
            MaterialInput::filled(&mut s.email)
                .label("Email")
                .is_error(true)
                .error_text("Enter a valid email address"),
        );
        c0.add(
            MaterialSelect::new(&mut s.select)
                .label("Country")
                .option(0, "Canada")
                .option(1, "Korea")
                .option(2, "United Kingdom")
                .width(320.0),
        );

        c1.add(
            MaterialInput::outlined(&mut s.password)
                .label("Password")
                .password(true)
                .trailing_icon("visibility"),
        );
        c1.add(
            MaterialInput::outlined(&mut s.bio)
                .label("Bio")
                .helper_text("Optional")
                .max_length(120)
                .show_character_count(true),
        );
        c1.add(
            MaterialSelect::new(&mut s.select2)
                .variant(SelectVariant::Outlined)
                .label("Plan")
                .placeholder("Choose a plan")
                .option(0, "Free")
                .option(1, "Pro")
                .width(320.0),
        );
    });
}

fn cards(ui: &mut egui::Ui) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        for (card, title) in [
            (MaterialCard2::elevated(), "Elevated"),
            (MaterialCard2::filled(), "Filled"),
            (MaterialCard2::outlined(), "Outlined"),
        ] {
            ui.add(
                card.header(title, Some("Card subtitle"))
                    .width(260.0)
                    .media_height(100.0)
                    .media_area(|ui| {
                        let rect = ui.available_rect_before_wrap();
                        let fill = role(ui, ColorRole::SecondaryContainer);
                        let glyph = role(ui, ColorRole::OnSecondaryContainer);
                        ui.painter().rect_filled(rect, 0.0, fill);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            ic("landscape"),
                            egui::FontId::proportional(40.0),
                            glyph,
                        );
                    })
                    .content(|ui| {
                        ui.label("Group related content and actions.");
                    })
                    .actions(|ui| {
                        ui.add(MaterialButton::filled_tonal("Open"));
                        ui.add(MaterialButton::text("Share"));
                    }),
            );
        }
    });
}

fn lists(ui: &mut egui::Ui) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        ui.add(
            MaterialList::new()
                .id(egui::Id::unique("shot_list_a"))
                .item(
                    ListItem::new("Inbox")
                        .leading_icon("inbox")
                        .trailing_text("24"),
                )
                .item(ListItem::new("Starred").leading_icon("star").selected(true))
                .item(ListItem::new("Sent").leading_icon("send"))
                .item(
                    ListItem::new("Drafts")
                        .leading_icon("drafts")
                        .trailing_text("3"),
                )
                .item(ListItem::new("Trash").leading_icon("delete").enabled(false)),
        );
        ui.add(
            MaterialList::new()
                .id(egui::Id::unique("shot_list_b"))
                .dividers(true)
                .item(
                    ListItem::new("Grace Hopper")
                        .leading_icon("account_circle")
                        .secondary_text("Compiler review at 3pm?")
                        .trailing_text("10:24"),
                )
                .item(
                    ListItem::new("Alan Turing")
                        .leading_icon("account_circle")
                        .secondary_text("Sent the new benchmark numbers"),
                )
                .item(
                    ListItem::new("Release notes")
                        .leading_icon("description")
                        .secondary_text("v0.1 changelog draft"),
                ),
        );
    });
}

fn data_table_scene(ui: &mut egui::Ui) {
    ui.add(
        data_table()
            .id(egui::Id::unique("shot_table"))
            .sortable_column("Dessert", 220.0, false)
            .sortable_column("Calories", 110.0, true)
            .sortable_column("Fat (g)", 100.0, true)
            .column("Carbs", 90.0, true)
            .column("Protein", 100.0, true)
            .sort_by(1, SortDirection::Descending)
            .allow_selection(true)
            .row(|r| {
                r.cell("Frozen yogurt")
                    .cell("159")
                    .cell("6.0")
                    .cell("24")
                    .cell("4.0")
            })
            .row(|r| {
                r.cell("Ice cream sandwich")
                    .cell("237")
                    .cell("9.0")
                    .cell("37")
                    .cell("4.3")
                    .selected(true)
            })
            .row(|r| {
                r.cell("Eclair")
                    .cell("262")
                    .cell("16.0")
                    .cell("24")
                    .cell("6.0")
            })
            .row(|r| {
                r.cell("Cupcake")
                    .cell("305")
                    .cell("3.7")
                    .cell("67")
                    .cell("4.3")
            })
            .row(|r| {
                r.cell("Gingerbread")
                    .cell("356")
                    .cell("16.0")
                    .cell("49")
                    .cell("3.9")
            }),
    );
}

fn navigation(ui: &mut egui::Ui, s: &mut DemoState) {
    padded(ui, |ui| {
        ui.add(
            MaterialTopAppBar::center_aligned("Top app bar")
                .id_salt("nav_bar_center")
                .navigation_icon("arrow_back", || {})
                .action_icon("more_vert", || {}),
        );
        ui.add(
            MaterialTabs::primary(&mut s.tab)
                .id_salt("nav_tabs_primary")
                .tab_with_icon("Flights", "flight")
                .tab_with_icon("Trips", "luggage")
                .tab_with_icon("Explore", "explore"),
        );
        ui.add(
            MaterialTabs::secondary(&mut s.tab2)
                .id_salt("nav_tabs_secondary")
                .tab("Overview")
                .tab("Specifications")
                .tab("Reviews"),
        );
        ui.add_space(4.0);
        ui.add(
            breadcrumbs()
                .item("Home")
                .item("Products")
                .item("Electronics")
                .active_item("Laptops"),
        );
    });
}

fn feedback(ui: &mut egui::Ui) {
    ui.columns_const(|[c0, c1]| {
        caption(c0, "Progress");
        c0.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            ui.add(MaterialProgress::circular().value(0.7));
            ui.add(MaterialProgress::circular().value(0.35));
        });
        c0.add_space(6.0);
        c0.add(MaterialProgress::linear().value(0.45).width(280.0));
        c0.add_space(6.0);
        c0.add(
            MaterialProgress::linear()
                .value(0.3)
                .buffer(0.6)
                .width(280.0),
        );

        caption(c1, "Badges");
        c1.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            for (icon, b) in [
                ("mail", badge("3")),
                ("notifications", badge("99+").color(BadgeColor::Error)),
                ("chat", badge_dot()),
            ] {
                let r = ui.add(MaterialIconButton::standard(icon));
                b.draw_on(ui, r.rect, BadgePosition::TopRight);
            }
        });
        c1.add_space(6.0);
        c1.horizontal(|ui| {
            ui.add(badge("NEW").color(BadgeColor::Primary));
            ui.add(badge("Beta").color(BadgeColor::Success));
            ui.add(badge("Draft").color(BadgeColor::Neutral));
        });
    });
}

fn dialog_scene(ui: &mut egui::Ui, s: &mut DemoState) {
    padded(ui, |ui| {
        ui.heading("Documents");
        ui.add(
            MaterialList::new()
                .id(egui::Id::unique("dialog_bg_list"))
                .item(ListItem::new("Quarterly report.pdf").leading_icon("description"))
                .item(ListItem::new("Roadmap.xlsx").leading_icon("table_chart"))
                .item(ListItem::new("Logo.svg").leading_icon("image")),
        );
    });
    dialog(
        egui::Id::unique("shot_dialog"),
        "Delete 3 files?",
        &mut s.dialog_open,
    )
    .icon("delete")
    .max_width(340.0)
    .content(|ui, _| {
        ui.label("These files will be moved to the trash and permanently deleted after 30 days.");
    })
    .action("Cancel", || {})
    .primary_action("Delete", || {})
    .show(ui.ctx());
}

fn tree_view_scene(ui: &mut egui::Ui, s: &mut DemoState) {
    let items = vec![TreeViewItem::new("src", "src")
        .icon("folder")
        .children(vec![
            TreeViewItem::new("lib", "lib.rs").icon("description"),
            TreeViewItem::new("theme", "theme.rs").icon("description"),
            TreeViewItem::new("widgets", "widgets")
                .icon("folder")
                .children(vec![
                    TreeViewItem::new("button", "button.rs").icon("description"),
                    TreeViewItem::new("chips", "chips.rs").icon("description"),
                ]),
        ])];
    ui.add(MaterialTreeView::new(&items, &mut s.tree));
}

fn theme_tile(ui: &mut egui::Ui, s: &mut DemoState) {
    ui.spacing_mut().item_spacing = Vec2::new(10.0, 12.0);
    ui.horizontal(|ui| {
        ui.add(MaterialButton::filled("Filled"));
        ui.add(MaterialButton::outlined("Outlined"));
    });
    ui.horizontal(|ui| {
        ui.add(MaterialChip::filter("Filter", &mut s.chips[0]));
        ui.add(MaterialSwitch::new(&mut s.switches[0]));
        ui.add(MaterialCheckbox::new(&mut s.checks[0], ""));
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.add(MaterialFab::primary().icon("add").size(FabSize::Small));
        ui.add(MaterialFab::tertiary().icon("edit").size(FabSize::Small));
        ui.add(
            MaterialProgress::circular()
                .value(0.65)
                .size(Vec2::splat(36.0)),
        );
    });
}

fn timeline_scene(ui: &mut egui::Ui) {
    ui.columns_const(|[c0, c1]| {
        caption(c0, "Alternating, with timestamps");
        c0.add(
            MaterialTimeline::new()
                .id(egui::Id::unique("shot_timeline_alt"))
                .position(TimelinePosition::Alternate)
                .item(
                    TimelineItem::new()
                        .content("Order placed")
                        .opposite_content("09:30")
                        .dot(TimelineDot::new().color(TimelineDotColor::Primary)),
                )
                .item(
                    TimelineItem::new()
                        .content("Packed")
                        .opposite_content("11:05")
                        .dot(TimelineDot::new().color(TimelineDotColor::Primary)),
                )
                .item(
                    TimelineItem::new()
                        .content("Out for delivery")
                        .opposite_content("14:40")
                        .dot(
                            TimelineDot::new()
                                .icon("local_shipping")
                                .size(28.0)
                                .color(TimelineDotColor::Secondary),
                        ),
                )
                .item(
                    TimelineItem::new()
                        .content("Delivered")
                        .opposite_content("pending")
                        .dot(TimelineDot::new().variant(TimelineDotVariant::Outlined)),
                ),
        );
        caption(c1, "Single column");
        c1.add(
            MaterialTimeline::new()
                .id(egui::Id::unique("shot_timeline_right"))
                .item(
                    TimelineItem::new()
                        .content("Repository created")
                        .dot(TimelineDot::new().color(TimelineDotColor::Primary)),
                )
                .item(
                    TimelineItem::new()
                        .content("First release, with a longer description that wraps onto a second line")
                        .dot(TimelineDot::new().color(TimelineDotColor::Primary)),
                )
                .item(
                    TimelineItem::new()
                        .content("v1.0 planned")
                        .dot(TimelineDot::new().variant(TimelineDotVariant::Outlined)),
                ),
        );
    });
}
