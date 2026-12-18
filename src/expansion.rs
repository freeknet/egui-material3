// ============================================================================
// Module:       expansion
// Description:  A collapsible section: a disclosure header over a body.
//
// Dependencies: egui; crate::{glyphs, paint, tokens, MaterialTheme, Density}
// ============================================================================

//! A collapsible section: a full-width header row with a disclosure
//! chevron, a title and optional supporting text, over a body that opens
//! and closes.
//!
//! Material 3 has no expansion panel; this is built from the list item's
//! parts so it sits among lists and forms:
//!
//! - **Header height**: the 48 dp minimum interactive size
//!   (`LocalMinimumInteractiveComponentSize`), 4 dp less per density step
//!   down to 24 dp, as the other controls shrink.
//! - **Title**: `TitleSmall` in `onSurface`; supporting text `BodySmall` in
//!   `onSurfaceVariant` (`ListTokens.ItemSupportingTextColor`).
//! - **Chevron**: `onSurfaceVariant`, at the theme's icon size for its
//!   density ([`Density::icon_size`]); pointing to the end when closed, down
//!   when open.
//! - **State layer and focus ring** as on every control; the header is one
//!   Tab stop, Space or Enter toggles it, and AccessKit reports it as a
//!   button with its expanded state.
//!
//! The open state is egui's [`CollapsingState`], so the body opens and closes
//! with egui's animation and an app can read or set it by id.
//!
//! ```rust
//! # use egui_material3::*;
//! # egui::__run_test_ui(|ui| {
//! MaterialExpansion::new("disabled-cues", "Disabled cues (3)")
//!     .supporting_text("Not played until enabled")
//!     .show(ui, |ui| {
//!         ui.label("Intro");
//!         ui.label("Outro");
//!     });
//! # });
//! ```

use egui::collapsing_header::CollapsingState;
use egui::{Align2, CornerRadius, Id, IdSalt, Pos2, Rect, Response, Sense, Ui, Vec2};

use crate::glyphs::{self, Glyph};
use crate::paint::{paint_focus_ring_if_focused, paint_state_layer_animated};
use crate::tokens::{ColorRole, InteractionState, LayoutDirection, TypeRole};
use crate::{Density, MaterialTheme};

/// The header height at density 0: the minimum interactive component size,
/// 48 dp (`LocalMinimumInteractiveComponentSize`).
pub const HEADER_HEIGHT: f32 = 48.0;
/// The header's start and end padding: `ListItem`'s 16 dp
/// (`ListItemStartPadding`, `ListItemEndPadding`).
const HORIZONTAL_PADDING: f32 = 16.0;
/// Space between the chevron and the title: `ListItem`'s 16 dp
/// (`LeadingContentEndPadding`).
const CHEVRON_GAP: f32 = 16.0;
/// The densest steps put the chevron 8 dp from its edge and the title, as a
/// dense list does; 16 dp of padding is most of a 24 dp row.
const DENSE_PADDING: f32 = 8.0;

/// A collapsible section. Build it, then call [`show`](Self::show) with the
/// body.
#[must_use = "call `.show(ui, |ui| ...)`"]
pub struct MaterialExpansion {
    salt: IdSalt,
    title: String,
    supporting_text: Option<String>,
    default_open: bool,
    enabled: bool,
    density: Option<i8>,
}

/// What [`MaterialExpansion::show`] returns.
pub struct ExpansionResponse<R> {
    /// The header row: `clicked()` when it was toggled this frame.
    pub header: Response,
    /// What the body returned, when it was shown this frame.
    pub body: Option<R>,
    /// Whether the section is open after this frame.
    pub open: bool,
}

impl MaterialExpansion {
    /// A section keyed by `id_salt` (unique among its siblings), headed by
    /// `title`.
    pub fn new(id_salt: impl egui::AsIdSalt, title: impl Into<String>) -> Self {
        Self {
            salt: IdSalt::new(id_salt),
            title: title.into(),
            supporting_text: None,
            default_open: false,
            enabled: true,
            density: None,
        }
    }

    /// A second, quieter line under the title.
    pub fn supporting_text(mut self, text: impl Into<String>) -> Self {
        self.supporting_text = Some(text.into());
        self
    }

    /// Whether the section starts open, before the user toggles it.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// A disabled header takes no clicks or focus and draws faint; the
    /// body keeps the state it had.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The density of this header, `-5..=0`, in place of the theme's.
    pub fn density(mut self, density: i8) -> Self {
        self.density = Some(density);
        self
    }

    /// The id egui keeps the open state under in `ui`, for
    /// [`CollapsingState::load`] and friends.
    pub fn state_id(&self, ui: &Ui) -> Id {
        ui.make_persistent_id(self.salt)
    }

    /// Draws the header, and `body` under it while the section is open.
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> ExpansionResponse<R> {
        let id = self.state_id(ui);
        let mut state = CollapsingState::load_with_default_open(ui.ctx(), id, self.default_open);
        let header = self.header(ui, state.is_open());
        if header.clicked() {
            state.toggle(ui);
        }
        let open = state.is_open();
        let body = state
            .show_body_unindented(ui, body)
            .map(|inner| inner.inner);
        ExpansionResponse { header, body, open }
    }

    fn header(&self, ui: &mut Ui, open: bool) -> Response {
        let theme = MaterialTheme::of(ui.ctx());
        let density = Density::new(MaterialTheme::resolve_density(ui.ctx(), self.density));
        let height = density.shrink(HEADER_HEIGHT, Density::MIN_CONTROL_HEIGHT);
        let padding = if density.steps() <= -3 {
            DENSE_PADDING
        } else {
            HORIZONTAL_PADDING
        };
        let gap = if density.steps() <= -3 {
            DENSE_PADDING
        } else {
            CHEVRON_GAP
        };
        let icon = density.icon_size();
        let rtl = match theme.layout_direction {
            LayoutDirection::Rtl => true,
            LayoutDirection::Ltr => false,
        };

        let title_font = TypeRole::TitleSmall.style().font_id(ui.ctx());
        let support_font = TypeRole::BodySmall.style().font_id(ui.ctx());
        let has_support = self.supporting_text.is_some();
        let text_height = ui.fonts_mut(|f| {
            f.row_height(&title_font)
                + if has_support {
                    f.row_height(&support_font)
                } else {
                    0.0
                }
        });
        let height = height.max(text_height + 8.0);
        let width = ui.available_width().max(padding * 2.0 + icon);
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(width, height),
            crate::a11y::sense(self.enabled, Sense::click()),
        );
        let label = self.title.clone();
        let enabled = self.enabled;
        response
            .widget_info(move || egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_expanded(open));

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let disabled = |c: egui::Color32| {
                if self.enabled {
                    c
                } else {
                    c.gamma_multiply(0.38)
                }
            };
            let on_surface = disabled(theme.color(ColorRole::OnSurface));
            let variant = disabled(theme.color(ColorRole::OnSurfaceVariant));
            let corner = CornerRadius::ZERO;
            paint_state_layer_animated(
                painter,
                response.id,
                rect,
                corner,
                theme.color(ColorRole::OnSurface),
                InteractionState::from_response(&response),
            );
            let (icon_x, text_x, align) = if rtl {
                (
                    rect.right() - padding - icon / 2.0,
                    rect.right() - padding - icon - gap,
                    Align2::RIGHT_CENTER,
                )
            } else {
                (
                    rect.left() + padding + icon / 2.0,
                    rect.left() + padding + icon + gap,
                    Align2::LEFT_CENTER,
                )
            };
            let glyph = if open {
                Glyph::ExpandMore
            } else {
                Glyph::ChevronRight
            };
            glyphs::paint(
                painter,
                Rect::from_center_size(Pos2::new(icon_x, rect.center().y), Vec2::splat(icon)),
                glyph,
                variant,
                rtl,
            );
            match &self.supporting_text {
                Some(support) => {
                    let title_h = ui.fonts_mut(|f| f.row_height(&title_font));
                    let support_h = ui.fonts_mut(|f| f.row_height(&support_font));
                    let top = rect.center().y - (title_h + support_h) / 2.0;
                    painter.text(
                        Pos2::new(text_x, top + title_h / 2.0),
                        align,
                        &self.title,
                        title_font,
                        on_surface,
                    );
                    painter.text(
                        Pos2::new(text_x, top + title_h + support_h / 2.0),
                        align,
                        support,
                        support_font,
                        variant,
                    );
                }
                None => {
                    painter.text(
                        Pos2::new(text_x, rect.center().y),
                        align,
                        &self.title,
                        title_font,
                        on_surface,
                    );
                }
            }
            paint_focus_ring_if_focused(painter, &response, corner);
        }
        response
    }
}
