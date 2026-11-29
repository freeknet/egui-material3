# egui-material3

[![crates.io](https://img.shields.io/crates/v/egui-material3.svg)](https://crates.io/crates/egui-material3)
[![docs.rs](https://docs.rs/egui-material3/badge.svg)](https://docs.rs/egui-material3)
[![license](https://img.shields.io/crates/l/egui-material3.svg)](#license)

[Material Design 3](https://m3.material.io/) components for [egui](https://github.com/emilk/egui):
buttons, chips, text fields, cards, lists, data tables, dialogs, navigation and more.
Every component takes its colors from a Material theme, so the whole UI follows light/dark
mode and any theme you export from the
[Material Theme Builder](https://material-foundation.github.io/material-theme-builder/).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png">
  <img src="docs/images/hero-light.png" alt="A project dashboard built with egui-material3: top app bar, navigation drawer, filter chips, cards, switches, a data table and an extended FAB">
</picture>

- **35+ components**: the standard Material 3 set plus data table, tree view, timeline,
  image list, carousel and an optional spreadsheet.
- **Theme-driven**: load a Material Theme Builder JSON, switch light/dark/auto and three
  contrast levels at runtime.
- **Builder API**: components implement `egui::Widget`, so they work with `ui.add(...)`
  like any built-in widget.
- **Depends only on `egui`**: no `eframe` requirement, so it fits any egui integration.

## Contents

- [Installation](#installation)
- [Quick start](#quick-start)
- [Theming](#theming)
- [Icons](#icons)
- [Components](#components)
- [Optional features](#optional-features)
- [Examples](#examples)
- [Contributing](#contributing)

## Installation

```sh
cargo add egui-material3
```

The crate targets egui `0.33`. Optional features are listed under
[Optional features](#optional-features).

## Quick start

```rust
use eframe::egui;
use egui_material3::{
    theme::{apply_theme, load_fonts, load_themes, set_theme_mode,
            setup_local_fonts_from_bytes, setup_local_theme, ThemeMode},
    MaterialButton, MaterialCheckbox, MaterialChip, MaterialSlider, MaterialSwitch,
};

fn main() -> eframe::Result {
    eframe::run_native(
        "My app",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            // Material Symbols font, used by icon names such as "check" or "add".
            setup_local_fonts_from_bytes(
                "MaterialSymbolsOutlined",
                include_bytes!("MaterialSymbolsOutlined[FILL,GRAD,opsz,wght].ttf"),
            );
            setup_local_theme(None); // None = built-in default theme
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
            ui.add(MaterialCheckbox::new(&mut self.notifications, "Email notifications"));

            if ui.add(MaterialSwitch::new(&mut self.dark_mode).text("Dark mode")).changed() {
                set_theme_mode(if self.dark_mode { ThemeMode::Dark } else { ThemeMode::Light });
                apply_theme(ctx, None::<fn() -> ThemeMode>);
            }

            ui.add(MaterialSlider::new(&mut self.volume, 0.0..=100.0).text("Volume"));
            ui.add(MaterialChip::filter("Starred only", &mut self.starred));

            if ui.add(MaterialButton::filled("Save").leading_icon("check")).clicked() {
                // ...
            }
        });
    }
}
```

The same program lives in [`examples/quickstart.rs`](examples/quickstart.rs):

```sh
cargo run --example quickstart
```

The Material Symbols font ships in this repository as
[`resources/MaterialSymbolsOutlined[FILL,GRAD,opsz,wght].ttf`](resources/). Copy it into your
project, or download it from [Google Fonts](https://fonts.google.com/icons).

## Theming

![Six bundled themes rendered with the same widgets: three in light mode, three in dark mode](docs/images/themes.png)

A theme is the JSON file the
[Material Theme Builder](https://material-foundation.github.io/material-theme-builder/) exports
(*Export → JSON*). It holds light, dark and medium/high-contrast schemes generated from one
seed color. The repository includes seven of them in [`resources/`](resources/).

```rust
use egui_material3::theme::{
    apply_theme, load_theme_from_json_str, load_themes, set_contrast_level, set_theme_mode,
    setup_local_theme, ContrastLevel, ThemeMode,
};

// Read a theme file at startup...
setup_local_theme(Some("assets/my-theme.json"));
load_themes();

// ...or compile it into the binary.
load_theme_from_json_str(include_str!("../assets/my-theme.json")).unwrap();

// Switch mode and contrast at any time, then re-apply to egui's visuals.
set_theme_mode(ThemeMode::Dark); // Light, Dark, or Auto (follows the OS)
set_contrast_level(ContrastLevel::High); // Normal, Medium, High
apply_theme(ctx, None::<fn() -> ThemeMode>);
```

`apply_theme` maps the scheme onto egui's own visuals (panels, windows, selection, text
cursor), so plain egui widgets match the Material components next to them.

To use a theme color in your own painting, look it up by its Material role name:

```rust
use egui_material3::get_global_color;

let fill = get_global_color("primaryContainer");
let text = get_global_color("onPrimaryContainer");
```

## Icons

Icons come from the [Material Symbols](https://fonts.google.com/icons) font registered in the
quick start. Every icon parameter takes the icon's name, as listed on Google Fonts:

```rust
ui.add(MaterialIconButton::filled("edit"));
ui.add(MaterialButton::filled("Upload").leading_icon("upload"));
ui.add(MaterialIcon::new("favorite").size(32.0));
```

Strings that are not a known icon name (a glyph such as `'\u{e3c9}'`, an emoji, plain text)
are drawn as given, so code that passes glyphs keeps working. To paint an icon yourself, get
its glyph with `material_symbol::material_symbol_text("edit")`.

## Components

Every image below is generated by
[`examples/screenshots.rs`](examples/screenshots.rs). Its source shows the full code for
each scene.

### Buttons

![Filled, tonal, elevated, outlined and text buttons; icon buttons; floating action buttons](docs/images/buttons.png)

```rust
ui.add(MaterialButton::filled("Filled"));
ui.add(MaterialButton::filled_tonal("Tonal"));
ui.add(MaterialButton::outlined("Next").trailing_icon("arrow_forward"));
ui.add(MaterialIconButton::toggle("bookmark", &mut self.saved));
ui.add(MaterialFab::primary().icon("edit").text("Compose").size(FabSize::Extended));
```

`MaterialButton`, `MaterialIconButton` (standard, filled, tonal, outlined, toggle), `MaterialFab`
(surface, primary, secondary, tertiary, branded; small, regular, large, extended).

### Selection controls

![Checkboxes, radio buttons, switches and sliders](docs/images/selection.png)

```rust
ui.add(MaterialCheckbox::new(&mut self.wifi, "Wi-Fi"));
ui.add(MaterialRadio::new(&mut self.size, Size::Medium, "Medium"));
ui.add(MaterialSwitch::new(&mut self.airplane).text("Airplane mode"));
ui.add(MaterialSlider::new(&mut self.volume, 0.0..=100.0).step(10.0));
ui.add(MaterialRangeSlider::new(&mut self.price, 0.0..=100.0));
```

`MaterialCheckbox` (with indeterminate state), `MaterialRadio`, `MaterialRadioGroup`,
`RadioListTile`, `MaterialSwitch`, `MaterialSlider`, `MaterialRangeSlider`.

### Chips

![Filter, assist, input and suggestion chips](docs/images/chips.png)

```rust
ui.add(MaterialChip::filter("Vegetarian", &mut self.vegetarian));
ui.add(assist_chip("Add to calendar").leading_icon("event"));
ui.add(input_chip("Ada Lovelace").removable(true));
ui.add(suggestion_chip("Sounds good"));
```

### Text fields and selects

![Filled and outlined text fields with icons, error and helper text, and dropdown selects](docs/images/text-fields.png)

```rust
ui.add(MaterialInput::filled(&mut self.name).label("Full name").leading_icon("person"));
ui.add(MaterialInput::outlined(&mut self.password).label("Password").password(true));
ui.add(
    MaterialSelect::new(&mut self.country)
        .label("Country")
        .option(0, "Canada")
        .option(1, "Korea"),
);
```

### Cards

![Elevated, filled and outlined cards with header, media, text and actions](docs/images/cards.png)

```rust
ui.add(
    MaterialCard2::elevated()
        .header("Elevated", Some("Card subtitle"))
        .media_area(|ui| { /* image or illustration */ })
        .content(|ui| { ui.label("Group related content and actions."); })
        .actions(|ui| {
            ui.add(MaterialButton::filled_tonal("Open"));
            ui.add(MaterialButton::text("Share"));
        }),
);
```

A card fills the width of a vertical layout and is 280pt wide in a horizontal one; set
`.width(..)` to choose. Its height follows its content.

### Lists

![Single-line navigation list with a selected item, and a two-line list with dividers](docs/images/lists.png)

```rust
ui.add(
    MaterialList::new()
        .dividers(true)
        .item(ListItem::new("Inbox").leading_icon("inbox").trailing_text("24"))
        .item(ListItem::new("Starred").leading_icon("star").selected(true))
        .item(
            ListItem::new("Grace Hopper")
                .secondary_text("Compiler review at 3pm?")
                .trailing_text("10:24"),
        ),
);
```

### Data table

![Sortable data table with row selection](docs/images/data-table.png)

```rust
ui.add(
    data_table()
        .sortable_column("Dessert", 220.0, false)
        .sortable_column("Calories", 110.0, true)
        .allow_selection(true)
        .row(|r| r.cell("Frozen yogurt").cell("159"))
        .row(|r| r.cell("Eclair").cell("262")),
);
```

Supports sorting, selection, sticky headers, per-row expandable drawers, custom cell widgets
and a progress bar. [`examples/nobel_prizes_example.rs`](examples/nobel_prizes_example.rs) loads
a real dataset into it.

### Navigation

![Center-aligned top app bar, primary tabs with icons, secondary tabs, and breadcrumbs](docs/images/navigation.png)

```rust
ui.add(
    MaterialTopAppBar::center_aligned("Top app bar")
        .navigation_icon("arrow_back", || {})
        .action_icon("more_vert", || {}),
);
ui.add(
    MaterialTabs::primary(&mut self.tab)
        .tab_with_icon("Flights", "flight")
        .tab_with_icon("Trips", "luggage"),
);
ui.add(breadcrumbs().item("Home").item("Products").active_item("Laptops"));
```

Also: `MaterialDrawer` (permanent, dismissible, modal; see the dashboard at the top),
`MaterialToolbar`, `MaterialMenu`.

### Progress and badges

![Circular and linear progress indicators, and badges on icon buttons](docs/images/feedback.png)

```rust
ui.add(MaterialProgress::circular().value(0.7));
ui.add(MaterialProgress::linear().value(0.3).buffer(0.6));

let bell = ui.add(MaterialIconButton::standard("notifications"));
badge("99+").color(BadgeColor::Error).draw_on(ui, bell.rect, BadgePosition::TopRight);
```

Also: `MaterialSnackbar`, `MaterialNotification`, `MaterialTooltip`, `MaterialActionSheet`.

### Dialogs

![Dark-mode confirmation dialog with an icon, supporting text and two actions](docs/images/dialog.png)

```rust
dialog("delete_dialog", "Delete 3 files?", &mut self.dialog_open)
    .icon("delete")
    .content(|ui, _| { ui.label("These files will be moved to the trash."); })
    .action("Cancel", || {})
    .primary_action("Delete", || {})
    .show(ctx);
```

### Timeline

![Alternating timeline with timestamps and an icon dot, and a single-column timeline with wrapped text](docs/images/timeline.png)

```rust
ui.add(
    MaterialTimeline::new()
        .position(TimelinePosition::Alternate)
        .item(
            TimelineItem::new()
                .content("Order placed")
                .opposite_content("09:30")
                .dot(TimelineDot::new().color(TimelineDotColor::Primary)),
        )
        .item(
            TimelineItem::new()
                .content("Out for delivery")
                .opposite_content("14:40")
                .dot(TimelineDot::new().icon("local_shipping").size(28.0)),
        ),
);
```

Positions: `Right` (default), `Left`, `Alternate`, `AlternateReverse`. Long content wraps
and the row grows to fit.

### Tree view

![Expandable file tree](docs/images/tree-view.png)

```rust
let items = vec![TreeViewItem::new("src", "src").icon("folder").children(vec![
    TreeViewItem::new("lib", "lib.rs").icon("description"),
])];
ui.add(MaterialTreeView::new(&items, &mut self.tree_state));
```

### Full component list

| Category | Components |
| --- | --- |
| Actions | `MaterialButton`, `MaterialIconButton`, `MaterialFab`, `MaterialActionSheet` |
| Selection | `MaterialCheckbox`, `MaterialRadio`, `MaterialRadioGroup`, `RadioListTile`, `MaterialSwitch`, `MaterialSlider`, `MaterialRangeSlider`, `MaterialChip`, `MaterialSelect` |
| Text input | `MaterialInput` (filled, outlined) |
| Containment | `MaterialCard2`, `MaterialDialog`, `MaterialList`, `MaterialLayoutGrid` |
| Navigation | `MaterialTopAppBar`, `MaterialTabs`, `MaterialDrawer`, `MaterialToolbar`, `MaterialBreadcrumbs`, `MaterialMenu` |
| Communication | `MaterialBadge`, `MaterialProgress`, `MaterialSnackbar`, `MaterialNotification`, `MaterialTooltip` |
| Data | `MaterialDataTable`, `MaterialTreeView`, `MaterialTimeline`, `MaterialDashCounter`, `MaterialSpreadsheet` (feature `spreadsheet`) |
| Media | `MaterialImageList` (standard, masonry, woven), `MaterialCarousel`, `MaterialIcon` |

Each component's builder methods are documented on [docs.rs](https://docs.rs/egui-material3).
[`egui_material3::mvvm`](https://docs.rs/egui-material3/latest/egui_material3/mvvm/) adds
optional reactive state helpers (`ValState`, `RefState`, `ViewModel`).

## Optional features

| Feature | Adds |
| --- | --- |
| `ondemand` | Loading `MaterialImageList` items from URLs (with an on-disk cache), and downloading Google Fonts named in `setup_google_fonts`. |
| `spreadsheet` | `MaterialSpreadsheet`: an editable grid backed by SQLite (`rusqlite` natively, `diesel` on wasm) with CSV and Excel import/export. |
| `svg_solar` | ~1,200 Solar icons as embedded SVG (~5 MB). |
| `svg_noto` | ~3,600 Noto emoji as embedded SVG (~36 MB). |
| `svg_twemoji` | ~3,700 Twemoji emoji as embedded SVG (~17 MB). |
| `svg_emoji` | All three SVG sets, and the `svg_emoji` module that exposes them. |

```sh
cargo add egui-material3 --features ondemand,spreadsheet
```

Image lists accept local paths, URLs (with `ondemand`) or raw bytes:

```rust
ui.add(
    image_list()
        .columns(3)
        .item_spacing(8.0)
        .item("Architecture", "assets/building.png")
        .items_from_urls(["https://example.com/photo.jpg"]),
);
```

With `svg_emoji` enabled, the SVG sets are lookup tables keyed by name or codepoint:

```rust
use egui_material3::svg_emoji::{NOTO_EMOJIS, SOLAR_ICONS, TWEMOJI};

let home = SOLAR_ICONS.get("home");
let grin = NOTO_EMOJIS.get("emoji_u1f600"); // 😀
let grin = TWEMOJI.get("1f600");
```

The SVG sets are downloaded during the build when you depend on the crates.io release.

## Examples

| Command | What it shows |
| --- | --- |
| `cargo run --example quickstart` | The quick start above. |
| `cargo run --example stories` | Interactive gallery: one window per component with live controls, plus a theme editor. |
| `cargo run --example widget_gallery_example` | All core widgets on one page, with theme mode and contrast switches. |
| `cargo run --example nobel_prizes_example` | Data table over a real dataset. |
| `cargo run --example mvvm_counter_example` | MVVM state helpers, minimal. |
| `cargo run --example mvvm_todo_example` | MVVM state helpers in a todo app. |
| `cargo run --example svg_icon_demo --features svg_emoji` | Browsing the SVG icon and emoji sets. |
| `cargo run --example screenshots` | Regenerates every image in this README into `docs/images/`. |
| `cd examples/ondemand && cargo run` | Image lists loading from URLs. |
| `cd examples/package && cargo run` | A standalone app with its own bundled font and theme. |

Add `--features spreadsheet` to `stories` to include the spreadsheet window.

## Contributing

Issues and pull requests are welcome at
[github.com/nikescar/egui-material3](https://github.com/nikescar/egui-material3/issues).
If you change how a component looks, run `cargo run --example screenshots` and commit the
updated images with your change.

See also [CHANGELOG.md](CHANGELOG.md), [TROUBLESHOOT.md](TROUBLESHOOT.md) and
[CREDITS.md](CREDITS.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-Apache-2.0](LICENSE-Apache-2.0))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
