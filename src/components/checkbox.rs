//! Checkbox component: State = Unchecked · Hover · Checked. The 18 px box keeps
//! the design's geometry; its hit area grows to 44 px wide within the row.

use std::hash::Hash;

use egui::{CornerRadius, CursorIcon, Rect, Response, Sense, Stroke, StrokeKind, Ui};

use crate::components::icon::Icon;
use crate::theme;

pub fn checkbox(
    ui: &Ui,
    id_salt: impl Hash + std::fmt::Debug,
    rect: Rect,
    hit: Rect,
    checked: bool,
) -> Response {
    let response = ui.interact(hit, ui.scope_id().with(id_salt), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    let radius = CornerRadius::same(theme::radius::SM);

    if checked {
        painter.rect_filled(rect, radius, theme::p().primary);
        Icon::Check
            .image(12.0, 2.0, theme::p().on_primary)
            .paint_at(
                ui,
                Rect::from_center_size(rect.center(), egui::Vec2::splat(12.0)),
            );
    } else {
        let color = if hovered {
            theme::p().text
        } else {
            theme::p().text_muted
        };
        // A filled box reads better on every surface than an outline alone.
        painter.rect_filled(rect, radius, theme::p().input);
        painter.rect_stroke(rect, radius, Stroke::new(1.5, color), StrokeKind::Inside);
    }

    if response.has_focus() {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(theme::FOCUS_STROKE, theme::p().focus),
            StrokeKind::Outside,
        );
    }

    response.on_hover_cursor(CursorIcon::PointingHand)
}
