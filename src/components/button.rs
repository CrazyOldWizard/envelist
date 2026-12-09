//! Button component: Style (Primary · Secondary · Ghost) × State (Default ·
//! Hover · Disabled). Hover is derived from the pointer, disabled from the API.

use std::hash::Hash;

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Rect, Response, Sense, Stroke, StrokeKind, Ui,
};

use crate::text::{self, Spec};
use crate::theme::{self, space};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Secondary,
    Ghost,
}

impl ButtonStyle {
    pub fn pad_x(self) -> f32 {
        match self {
            ButtonStyle::Primary | ButtonStyle::Secondary => space::S16,
            ButtonStyle::Ghost => space::S12,
        }
    }
}

/// Width a hugging button needs for `label` in this style.
pub fn hugging_width(ui: &Ui, label: &str, style: ButtonStyle) -> f32 {
    let spec = Spec::new(
        theme::semibold(theme::LABEL),
        theme::LABEL.line,
        theme::TEXT,
    );
    (text::width(ui.painter(), &spec, label) + style.pad_x() * 2.0).max(theme::MIN_TARGET)
}

fn palette(style: ButtonStyle, enabled: bool, hovered: bool) -> (Color32, Stroke, Color32) {
    let (fill, stroke, label) = match style {
        ButtonStyle::Primary => (theme::PRIMARY, Stroke::NONE, theme::ON_PRIMARY),
        ButtonStyle::Secondary => (
            Color32::TRANSPARENT,
            theme::hairline(theme::BORDER),
            theme::TEXT,
        ),
        ButtonStyle::Ghost => (Color32::TRANSPARENT, Stroke::NONE, theme::TEXT_MUTED),
    };
    if !enabled {
        return match style {
            ButtonStyle::Primary => (theme::SURFACE, Stroke::NONE, theme::TEXT_SUBTLE),
            ButtonStyle::Secondary => (
                Color32::TRANSPARENT,
                theme::hairline(theme::BORDER),
                theme::TEXT_SUBTLE,
            ),
            ButtonStyle::Ghost => (Color32::TRANSPARENT, Stroke::NONE, theme::TEXT_SUBTLE),
        };
    }
    if hovered {
        return match style {
            ButtonStyle::Primary => (theme::PRIMARY_HOVER, Stroke::NONE, theme::ON_PRIMARY),
            ButtonStyle::Secondary => (theme::HOVER, theme::hairline(theme::BORDER), theme::TEXT),
            ButtonStyle::Ghost => (theme::HOVER, Stroke::NONE, theme::TEXT),
        };
    }
    (fill, stroke, label)
}

/// Paints `label` centred in `rect` and returns the interaction response. The
/// hit area is grown to the 44 px minimum target without moving the artwork.
pub fn button(
    ui: &Ui,
    id_salt: impl Hash + std::fmt::Debug,
    rect: Rect,
    label: &str,
    style: ButtonStyle,
    enabled: bool,
) -> Response {
    let hit = Rect::from_center_size(
        rect.center(),
        egui::vec2(
            rect.width().max(theme::MIN_TARGET),
            rect.height().max(theme::MIN_TARGET),
        ),
    );
    let response = ui.interact(hit, ui.scope_id().with(id_salt), Sense::click());
    let hovered = enabled && response.hovered();
    let (fill, stroke, label_color) = palette(style, enabled, hovered);

    let painter = ui.painter();
    let radius = CornerRadius::same(theme::radius::MD);
    if fill != Color32::TRANSPARENT || stroke != Stroke::NONE {
        painter.rect(rect, radius, fill, stroke, StrokeKind::Inside);
    }
    if response.has_focus() && enabled {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(theme::FOCUS_STROKE, theme::FOCUS),
            StrokeKind::Outside,
        );
    }
    let spec = Spec::new(
        theme::semibold(theme::LABEL),
        theme::LABEL.line,
        label_color,
    );
    text::draw(painter, rect, Align2::CENTER_CENTER, &spec, label);

    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}
