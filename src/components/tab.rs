//! Tab component: State = Default · Hover · Active. 204×36, radius 4, 8/12
//! padding, 8 gap, 13/20 SemiBold label.

use std::hash::Hash;

use egui::{Align2, Color32, CornerRadius, CursorIcon, Rect, Response, Sense, StrokeKind, Ui};

use crate::components::icon::Icon;
use crate::text::{self, Spec};
use crate::theme::{self, space};

pub fn tab(
    ui: &Ui,
    id_salt: impl Hash + std::fmt::Debug,
    rect: Rect,
    hit: Rect,
    icon: Icon,
    label: Option<&str>,
    active: bool,
) -> Response {
    let response = ui.interact(hit, ui.scope_id().with(id_salt), Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    let radius = CornerRadius::same(theme::radius::SM);

    let fill = if active {
        theme::p().selected
    } else if hovered {
        theme::p().hover
    } else {
        Color32::TRANSPARENT
    };
    if fill != Color32::TRANSPARENT {
        painter.rect_filled(rect, radius, fill);
    }

    let color = if active || hovered {
        theme::p().text
    } else {
        theme::p().text_muted
    };
    let icon_rect = match label {
        Some(_) => Rect::from_min_size(
            egui::pos2(
                rect.left() + space::S12,
                rect.center().y - theme::ICON / 2.0,
            ),
            egui::Vec2::splat(theme::ICON),
        ),
        None => Rect::from_center_size(rect.center(), egui::Vec2::splat(theme::ICON)),
    };
    icon.paint(ui, icon_rect, color);

    if let Some(label) = label {
        let label_rect = Rect::from_min_max(
            egui::pos2(
                rect.left() + space::S12 + theme::ICON + space::S8,
                rect.top(),
            ),
            egui::pos2(rect.right() - space::S12, rect.bottom()),
        );
        let spec = Spec::new(theme::semibold(theme::label()), theme::label().line, color);
        text::draw(painter, label_rect, Align2::LEFT_CENTER, &spec, label);
    }

    if response.has_focus() {
        painter.rect_stroke(
            rect,
            radius,
            egui::Stroke::new(theme::FOCUS_STROKE, theme::p().focus),
            StrokeKind::Outside,
        );
    }

    response.on_hover_cursor(CursorIcon::PointingHand)
}
