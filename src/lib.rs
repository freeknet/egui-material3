//! # egui-material3
//!
//! [Material Design 3](https://m3.material.io/) components for [egui](https://github.com/emilk/egui).
//! Every component takes its colors from a Material theme, so the whole UI follows
//! light/dark mode and any theme exported from the
//! [Material Theme Builder](https://material-foundation.github.io/material-theme-builder/).
//!
//! ![Dashboard built with egui-material3](https://raw.githubusercontent.com/nikescar/egui-material3/main/docs/images/hero-light.png)
//!
//! The [README](https://github.com/nikescar/egui-material3#readme) has a screenshot and a
//! snippet for every component group.
//!
//! ## Quick start
//!
//! ```sh
//! cargo add egui-material3
//! ```
//!
//! ```rust,no_run
//! use eframe::egui;
//! use egui_material3::{
//!     theme::{apply_theme, load_fonts, load_themes, setup_local_fonts_from_bytes,
//!             setup_local_theme, ThemeMode},
//!     MaterialButton, MaterialCheckbox, MaterialSlider,
//! };
//!
//! fn main() -> eframe::Result {
//!     eframe::run_native(
//!         "My app",
//!         eframe::NativeOptions::default(),
//!         Box::new(|cc| {
//!             // Material Symbols font, used by icon names such as "check".
//!             setup_local_fonts_from_bytes(
//!                 "MaterialSymbolsOutlined",
//!                 include_bytes!("../resources/MaterialSymbolsOutlined[FILL,GRAD,opsz,wght].ttf"),
//!             );
//!             setup_local_theme(None); // None = built-in default theme
//!             load_fonts(&cc.egui_ctx);
//!             load_themes();
//!             apply_theme(&cc.egui_ctx, None::<fn() -> ThemeMode>);
//!             Ok(Box::<App>::default())
//!         }),
//!     )
//! }
//!
//! #[derive(Default)]
//! struct App {
//!     checked: bool,
//!     volume: f32,
//! }
//!
//! impl eframe::App for App {
//!     fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
//!         egui::CentralPanel::default().show(ctx, |ui| {
//!             ui.add(MaterialCheckbox::new(&mut self.checked, "Email notifications"));
//!             ui.add(MaterialSlider::new(&mut self.volume, 0.0..=100.0).text("Volume"));
//!             if ui.add(MaterialButton::filled("Save").leading_icon("check")).clicked() {
//!                 // ...
//!             }
//!         });
//!     }
//! }
//! ```
//!
//! ## Theming
//!
//! A theme is the JSON file exported by the Material Theme Builder. Load it from disk with
//! [`theme::setup_local_theme`] + [`theme::load_themes`], or embed it with
//! [`theme::load_theme_from_json_str`]. Change the mode and contrast at runtime with
//! [`theme::set_theme_mode`] and [`theme::set_contrast_level`], then call
//! [`theme::apply_theme`] so egui's own visuals match.
//!
//! ```rust,ignore
//! use egui_material3::theme::{apply_theme, set_theme_mode, ThemeMode};
//!
//! set_theme_mode(ThemeMode::Dark); // Light, Dark, or Auto (follows the OS)
//! apply_theme(ctx, None::<fn() -> ThemeMode>);
//! ```
//!
//! Use [`get_global_color`] with a Material role name (`"primary"`, `"surfaceContainer"`,
//! `"onSurfaceVariant"`, ...) to paint your own UI in theme colors.
//!
//! ## Icons
//!
//! Icons come from the Material Symbols font. Every icon parameter takes the icon name
//! (`"add"`, `"favorite"`); strings that are not a known name are drawn as given. See
//! [`material_symbol::resolve_icon`] and [`material_symbol::material_symbol_text`].
//!
//! ## Components
//!
//! | Category | Components |
//! | --- | --- |
//! | Actions | [`MaterialButton`], [`MaterialIconButton`], [`MaterialFab`], [`MaterialActionSheet`] |
//! | Selection | [`MaterialCheckbox`], [`MaterialRadio`], [`MaterialRadioGroup`], [`RadioListTile`], [`MaterialSwitch`], [`MaterialSlider`], [`MaterialRangeSlider`], [`MaterialChip`], [`MaterialSelect`] |
//! | Text input | [`MaterialInput`] |
//! | Containment | [`MaterialCard2`], [`MaterialDialog`], [`MaterialList`], [`MaterialLayoutGrid`] |
//! | Navigation | [`MaterialTopAppBar`], [`MaterialTabs`], [`MaterialDrawer`], [`MaterialToolbar`], [`MaterialBreadcrumbs`], [`MaterialMenu`] |
//! | Communication | [`MaterialBadge`], [`MaterialProgress`], [`MaterialSnackbar`], [`MaterialNotification`], [`MaterialTooltip`] |
//! | Data | [`MaterialDataTable`], [`MaterialTreeView`], [`MaterialTimeline`], [`MaterialDashCounter`], `MaterialSpreadsheet` (feature `spreadsheet`) |
//! | Media | [`MaterialImageList`], [`MaterialCarousel`], [`MaterialIcon`] |
//!
//! ## Optional features
//!
//! - `ondemand`: image list items from URLs (cached on disk) and Google Fonts downloads.
//! - `spreadsheet`: `MaterialSpreadsheet`, an editable grid backed by SQLite with CSV and
//!   Excel import/export.
//! - `svg_solar`, `svg_noto`, `svg_twemoji`: embedded SVG icon and emoji sets;
//!   `svg_emoji` enables all three and the `svg_emoji` module that exposes them.
//!
//! ## Examples
//!
//! ```sh
//! cargo run --example quickstart              # the code above
//! cargo run --example stories                 # one interactive window per component
//! cargo run --example widget_gallery_example  # everything on one page
//! cargo run --example nobel_prizes_example    # data table over a real dataset
//! ```

pub mod actionsheet;
pub mod badge;
pub mod breadcrumbs;
pub mod button;
pub mod card2;
pub mod carousel;
pub mod checkbox;
pub mod chips;
pub mod dashcounter;
pub mod datatable;
pub mod dialog;
pub mod drawer;
#[cfg(feature = "spreadsheet")]
pub mod egui_smol;
pub mod fab;
pub mod icon;
pub mod iconbutton;
pub mod image_utils;
pub mod imagelist;
pub mod input;
pub mod layoutgrid;
pub mod list;
pub mod material_symbol;
pub mod menu;
pub mod notification;
pub mod noto_emoji;
pub mod progress;
pub mod radio;
pub mod select;
pub mod slider;
pub mod snackbar;
pub mod spreadsheet;
#[cfg(feature = "svg_emoji")]
pub mod svg_emoji;
pub mod switch;
pub mod tabs;
pub mod theme;
pub mod timeline;
pub mod toolbar;
pub mod tooltip;
pub mod topappbar;
pub mod treeview;

// MVVM support module
pub mod mvvm;

pub use {
    actionsheet::{action_sheet, ActionButton, ActionGroup, MaterialActionSheet},
    badge::{badge, badge_dot, BadgeColor, BadgePosition, BadgeSize, MaterialBadge},
    breadcrumbs::{breadcrumbs, MaterialBreadcrumbs},
    button::{MaterialButton, MaterialButtonVariant},
    card2::{elevated_card2, filled_card2, outlined_card2, Card2Variant, MaterialCard2},
    carousel::{carousel, CarouselItem, MaterialCarousel},
    checkbox::{checkbox, MaterialCheckbox},
    chips::{assist_chip, filter_chip, input_chip, suggestion_chip, ChipVariant, MaterialChip},
    dashcounter::{dashcounter, CounterCard, MaterialDashCounter},
    datatable::{
        data_table, CellContent, ColumnWidth, DataTableCell, DataTableColumn, DataTableRow,
        DataTableSource, DataTableState, DataTableTheme, HAlign, MaterialDataTable, RowAction,
        SortDirection, VAlign,
    },
    dialog::{dialog, MaterialDialog},
    drawer::{
        dismissible_drawer, modal_drawer, permanent_drawer, standard_drawer, DrawerAlignment,
        DrawerHeader, DrawerItem, DrawerSection, DrawerThemeData, DrawerVariant, MaterialDrawer,
    },
    egui::TextEdit, // Re-export egui's TextEdit
    fab::{
        fab_branded, fab_primary, fab_secondary, fab_surface, fab_tertiary, google_branded_icon,
        FabSize, FabVariant, MaterialFab, SvgIcon, SvgPath,
    },
    icon::{icon, MaterialIcon},
    iconbutton::{
        icon_button_filled, icon_button_filled_tonal, icon_button_outlined, icon_button_standard,
        icon_button_toggle, IconButtonVariant, MaterialIconButton,
    },
    imagelist::{
        image_list, masonry_image_list, woven_image_list, ImageListItem, ImageListVariant,
        MaterialImageList,
    },
    input::{InputVariant, MaterialInput},
    layoutgrid::{debug_layout_grid, layout_grid, GridTile, GridTileBar, MaterialLayoutGrid},
    list::{
        ListItem, ListTileStyle, ListTileTitleAlignment, MaterialList, MaterialListState,
        VisualDensity,
    },
    menu::{
        menu, menu_item, Corner, FocusState, MaterialMenu, MenuBarThemeData, MenuButtonThemeData,
        MenuItem, MenuStyle, MenuThemeData, Positioning,
    },
    notification::{
        notification, MaterialNotification, MaterialNotificationWithOffset, NotificationAlign,
    },
    progress::{circular_progress, linear_progress, MaterialProgress, ProgressVariant},
    radio::{
        radio, radio_group, radio_list_tile, ListTileControlAffinity, MaterialRadio,
        MaterialRadioGroup, RadioListTile,
    },
    select::{select, MaterialSelect, MenuAlignment, SelectVariant},
    slider::{
        range_slider, slider, MaterialRangeSlider, MaterialSlider, RangeValues, SliderInteraction,
        ThumbShape,
    },
    snackbar::{
        snackbar, snackbar_with_action, MaterialSnackbar, SnackBarBehavior, SnackbarPosition,
    },
    switch::{switch, MaterialSwitch},
    tabs::{tabs_primary, tabs_secondary, MaterialTabs, TabVariant},
    theme::{
        get_global_color, get_global_theme, update_global_theme, ContrastLevel,
        MaterialThemeContext, MaterialThemeFile, ThemeMode,
    },
    timeline::{
        timeline, MaterialTimeline, TimelineDot, TimelineDotColor, TimelineDotVariant,
        TimelineItem, TimelinePosition,
    },
    toolbar::{toolbar, MaterialToolbar, ToolbarElevation},
    tooltip::{
        show_tooltip_on_hover, show_tooltip_on_hover_custom, tooltip, with_tooltip,
        MaterialTooltip, TooltipPosition,
    },
    topappbar::{
        center_aligned_top_app_bar, large_top_app_bar, medium_top_app_bar, top_app_bar,
        MaterialTopAppBar, TopAppBarVariant,
    },
    treeview::{tree_view, MaterialTreeView, TreeViewItem, TreeViewState},
};

#[cfg(feature = "spreadsheet")]
pub use spreadsheet::{
    column, integer_column, number_column, text_column, ColumnDef, ColumnType, FileFormat,
    MaterialSpreadsheet, RowData, SpreadsheetAction, SpreadsheetDataModel,
};
