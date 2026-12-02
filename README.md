# egui-material3

Material Design 3 components for [egui](https://github.com/emilk/egui) 0.37,
with per-context theming, the Material type scale and Material Symbols
icons. Token values (colour roles, type scale, shapes, elevation, state
layers, motion durations, easings and springs, component sizes) come from
the Jetpack Compose `material3` token files.

## Screenshots

<img src="./resources/screenshot.png" alt="Material Design Components" width="600"/>

## Features

- **Material 3 components**: buttons, icon buttons, FABs and the FAB menu,
  chips, checkboxes, radios, switches, sliders, text, number and select
  fields, search, menus, dialogs, sheets, snackbars, tooltips, banners,
  lists, cards, carousels, navigation bars, rails and drawers, app bars,
  toolbars, date and time pickers, progress and loading indicators, and
  more (see the [component table](#components)).
- **Per-context themes**: each egui context (each viewport, each test)
  holds its own `MaterialTheme`: light or dark, Normal, Medium or High
  contrast, from Compose's baseline scheme or a Material Theme Builder
  export. Theme-derived success and warning colours
  (`MaterialTheme::success()` / `warning()`).
- **Motion**: Compose's durations, easings and Standard / Expressive
  springs. Selection controls, buttons, chips, tabs, navigation, sheets,
  dialogs, menus, tooltips, snackbars, the search view and elevation
  changes animate; `MaterialTheme::set_reduce_motion` turns every one of
  them into an immediate change.
- **Typography and icons**: bundled Roboto at the type scale's weights and
  Material Symbols Outlined (Rounded and Sharp behind features), installed
  with one call (`fonts::install`); glyphs from app-registered fonts as
  icons (`Icon::glyph`); optional SVG icons and emoji collections.
- **Desktop density**: dense switches, radios, lists and icon buttons,
  28 dp and 24 dp text fields, a 36 dp search bar, 28 dp list rows, and
  virtualised lists and grids (`show_rows`) for long collections.
- **Accessibility**: widgets describe themselves to AccessKit (roles,
  names, checked and selected state, live regions), take keyboard focus
  and show the Material focus ring.
- **Right-to-left layouts** through the theme's `layout_direction`.

## Installation

```bash
cargo add egui-material3
```

No feature is on by default; see [Cargo features](#cargo-features).

The crate depends on `egui` only, not on `eframe` (on any desktop target,
Linux included): add `eframe` yourself, with the features your app wants.

## Quick start

```rust,no_run
use eframe::egui;
use egui_material3::{fonts, MaterialButton, MaterialCheckbox, MaterialSwitch, MaterialTheme};

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Material 3",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            // Roboto at the type scale's weights, Material Symbols, and the
            // type scale mapped into egui's text styles.
            fonts::install(&cc.egui_ctx);
            // Compose's baseline light scheme for this context's widgets.
            MaterialTheme::set(&cc.egui_ctx, MaterialTheme::baseline(false));
            Ok(Box::<App>::default())
        }),
    )
}

#[derive(Default)]
struct App {
    checked: bool,
    wifi: bool,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            if ui.add(MaterialButton::filled("Save")).clicked() {
                // ...
            }
            ui.add(MaterialCheckbox::new(&mut self.checked, "Remember me"));
            ui.add(MaterialSwitch::new(&mut self.wifi).text("Wi-Fi"));
        });
    }
}
```

`MaterialTheme::set` gives the context's widgets their colours. To theme
egui's own visuals (panel and window backgrounds, text) and the type scale
as well, and to switch light/dark mode or contrast at runtime, use
`theme::apply_theme_context`:

```rust,ignore
use egui_material3::theme::{apply_theme_context, theme_context_of, ContrastLevel, ThemeMode};

let mut settings = theme_context_of(ctx);
settings.theme_mode = ThemeMode::Dark;
settings.contrast_level = ContrastLevel::High;
apply_theme_context(ctx, &settings, None::<fn() -> ThemeMode>);
```

A Theme Builder export loads with `MaterialTheme::from_theme_file`, or
through `theme::setup_local_theme` and `theme::load_themes`. Custom
widgets read colours with `MaterialTheme::of(ctx).color(ColorRole::Primary)`.

### Reduced motion

```rust,ignore
// Map the OS "reduce motion" / "remove animations" setting to this flag:
// every Material animation then jumps to its end state.
MaterialTheme::set_reduce_motion(ctx, true);
```

The flag is per context. Indeterminate progress and loading indicators
keep moving, since their motion is the information. egui's own widgets
and popups follow `Style::animation_time`, which the app sets separately.

### Density and type scale

A dense desktop app does not have to pass `.density()`, `.dense()` or
`.small()` to every widget. Set them once on the theme:

```rust,ignore
use egui_material3::{Density, MaterialTheme};

MaterialTheme::set(
    ctx,
    MaterialTheme::baseline(false)
        .with_density(Density::new(-3)) // -5..=0, default 0
        .with_type_scale(0.875),        // 0.75..=1.25, default 1.0
);
```

`Density` follows Compose's `VisualDensity`: each step below zero takes
4 dp off a control's container height, to 24 dp, and below zero the 48 dp
minimum touch target is off. Text fields, number fields and selects keep
their own 8 dp-per-step table (56, 48, 40, 32 dp, then 28 and 24 dp at -4
and -5); switches go dense at -2; checkbox and radio state layers shrink
from 40 dp to 24 dp. Covered: buttons, icon buttons, text, number and
select fields, segmented buttons, switches, checkboxes, radios, chips,
tabs, list rows, menu items and navigation rail items. A widget's own
explicit setting (`.density(..)`, `.dense(..)`, `.compact(..)`, `.small()`,
`.size(..)`, `.height(..)`) always wins; the theme applies only to what the
caller left unset.

`type_scale` multiplies every type-scale size and line height, in
`TypeStyle::font_id`, `text_format` and `layout_job` and in the egui text
styles. Custom widgets that need the numbers read `TypeStyle::scaled(ctx)`.
Density 0 and scale 1.0, the defaults, change nothing.
`theme::apply_theme_context` keeps the density and scale already set on the
context.

## Components

| Group | Components |
|---|---|
| Buttons | `MaterialButton` (filled, tonal, elevated, outlined, text; extra small to extra large, round and square), `MaterialIconButton` (standard, filled, tonal, outlined, toggle, dense), `MaterialFab` (small to large, extended), `FabMenu`, `ButtonGroup`, `SplitButton`, `SegmentedButton` |
| Selection | `MaterialCheckbox`, `MaterialRadio` / `MaterialRadioGroup` / `RadioListTile`, `MaterialSwitch` (with icons, dense), `MaterialSlider` / `MaterialRangeSlider` (Expressive sizes), `MaterialChip` (assist, filter, input, suggestion) |
| Text input | `MaterialInput` (filled and outlined, compact and 28/24 dp desktop densities, icon slots), `MaterialNumberField` (drag, step keys, validated typing), `MaterialSelect` (descriptions, filter, editable), `search::MaterialSearch` (docked and full-screen views, sections, empty text, 36 dp bar) |
| Pickers | `date_picker::DatePicker`, `DatePickerDialog`, `DockedDatePicker` (single date and range), `time_picker::TimePicker` (dial and input) |
| Menus | `MaterialMenu` (baseline and Expressive standard/vibrant styles, segmented groups, check and radio items, cascading submenus, custom content with `show_with`, context menus) |
| Navigation | `NavigationBar`, `NavigationRail`, `MaterialDrawer` (permanent, dismissible, modal), `MaterialTabs`, `MaterialBreadcrumbs` |
| App bars and toolbars | `MaterialTopAppBar` (small, center-aligned, medium, large, flexible; scroll behaviours), `MaterialBottomAppBar`, `MaterialToolbar` (docked), `MaterialFloatingToolbar` |
| Containment | `MaterialCard2` (elevated, filled, outlined), `MaterialDialog`, `FullScreenDialog`, `BottomSheet`, `SideSheet`, `MaterialActionSheet`, `MaterialDivider` |
| Communication | `MaterialSnackbar` and `SnackbarHost`, `MaterialTooltip` (widget- or pointer-anchored) and `RichTooltip`, `MaterialBanner`, `MaterialNotification`, `MaterialBadge`, `MaterialProgress` (linear, circular, wavy; `paint_at`), `LoadingIndicator` |
| Lists and data | `MaterialList` (one to three lines, segmented, dense and 28 dp rows, row gap and corners, hover-only rows, virtualised `show_rows`), `MaterialDataTable`, `MaterialTreeView`, `MaterialTimeline`, `MaterialDashCounter`, `MaterialSpreadsheet` (`spreadsheet` feature) |
| Media and layout | `MaterialCarousel` (multi-browse, uncontained, hero, full-screen), `MaterialImageList` (standard, masonry, woven), `MaterialLayoutGrid` (virtualised `show_rows`) |
| Icons | `MaterialIcon` and `Icon` (Material Symbols, glyphs from app fonts, textures, SVG with the `svg` feature), the `material_symbol` and `noto_emoji` codepoint tables, the `svg_emoji` collections |

## Cargo features

| Feature | What it adds |
|---|---|
| `svg` | SVG icons rasterised with resvg: `Icon::Svg`, `MaterialIconButton::svg` / `svg_data`, `MaterialFab::svg_data`, `image_utils::svg_to_png_bytes` / `create_texture_from_svg`. Without it an SVG icon paints nothing and those functions return an error. |
| `system-theme` | `theme::detect_os_theme()` (and so `ThemeMode::Auto`) follows the OS light/dark setting, through the dark-light crate. Without it, it returns `ThemeMode::Light`; read egui's `ctx.system_theme()` instead. |
| `symbols_rounded`, `symbols_sharp` | Material Symbols Rounded / Sharp faces besides Outlined (about 2 MB each). `fonts::install_outlined` (or `add_material_fonts_outlined` / `add_symbols_outlined`) registers Outlined only, and the other faces are not linked in even when a dependency turns these features on. |
| `ondemand` | Online images in `MaterialImageList`, and Google Fonts downloads in `theme::setup_google_fonts`. |
| `spreadsheet` | `MaterialSpreadsheet`, with an SQLite backend (rusqlite). |
| `svg_solar`, `svg_noto`, `svg_twemoji`, `svg_emoji` | Embedded SVG collections: Solar icons (about 1,200), Noto emoji (about 3,600), Twemoji (about 3,700), or all three. Each turns on `svg`. `build.rs` downloads the files when building from crates.io. |

To keep the behaviour of releases where SVG and OS theme detection were
always on:

```toml
egui-material3 = { version = "...", features = ["svg", "system-theme"] }
```

## Migrating from the global theme API

Earlier releases kept one process-wide theme. The theme now lives in each
egui context, so two viewports (or two tests running in parallel) can
differ. The old functions still compile, as deprecated shims that read or
change the process-wide default, which only contexts without a theme of
their own follow.

| Before | Now |
|---|---|
| `get_global_color("primary")`, `get_global_color_role(role)` | `MaterialTheme::of(ctx).color(ColorRole::Primary)` |
| `get_global_theme()` | `theme_context_of(ctx)` (settings) or `MaterialTheme::of(ctx)` (resolved colours) |
| `update_global_theme(settings)` | `apply_theme_context(ctx, &settings, ..)`, or `MaterialTheme::set(ctx, theme)` for widget colours only |
| `set_theme_mode(mode)`, `set_contrast_level(level)` | change `theme_mode` / `contrast_level` on `theme_context_of(ctx)` and pass it to `apply_theme_context` |
| `get_theme_mode()`, `get_contrast_level()` | `theme_context_of(ctx).theme_mode` / `.contrast_level` |
| `DrawerThemeData::material2_defaults()` | `DrawerThemeData::material2_defaults_with(&MaterialTheme::of(ctx))`, or the Material 3 defaults |
| `setup_local_fonts(Some("...MaterialSymbols..."))` and `load_fonts(ctx)` for icons | `fonts::install(ctx)` (bundled Roboto and Material Symbols) |

`theme::setup_local_theme`, `load_themes` and `load_fonts` still work and
fill the process-wide default; call `apply_theme_context` (or
`MaterialTheme::set`) afterwards to give a context its own theme.

## Examples

```bash
# The component gallery: one window per component, with light/dark mode,
# contrast, theme files and reduced motion
cargo run --example stories --features spreadsheet,svg,system-theme

# A showcase of the components with theme switching
cargo run --example widget_gallery_example

# A data table over the Nobel Prize data
cargo run --example nobel_prizes_example

# SVG icons (svg_solar feature)
cargo run --example svg_icon_demo --features svg_solar
```

`examples/ondemand` (online images) and `examples/package` (a standalone
app with bundled resources) are crates of their own: `cd` into them and
`cargo run`.

## Documentation

- [API documentation](https://docs.rs/egui-material3)
- [Material Design 3](https://m3.material.io/)
- [Material Theme Builder](https://m3.material.io/theme-builder)

## Contributing

Contributions are welcome! Please check the [issues](https://github.com/nikescar/egui-material3/issues) for open tasks or create a new one.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-Apache-2.0](LICENSE-Apache-2.0) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.
