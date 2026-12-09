//! Entry row component: State = Todo · Hover · Done · Note (plus the archived
//! hover that reveals Restore). 38 px tall, radius 8, 8/12 padding, 12 gap.

use std::hash::Hash;

use egui::{Align2, CornerRadius, CursorIcon, Rect, Response, Sense, Ui};

use crate::components::{checkbox, icon::Icon};
use crate::text::{self, Spec};
use crate::theme::{self, space};

pub struct RowSpec<'a> {
    pub text: &'a str,
    pub meta: &'a str,
    pub checkbox: bool,
    pub done: bool,
    pub hover_fill: bool,
    pub restore: bool,
}

pub struct RowOutcome {
    pub row: Response,
    pub checkbox: Option<Response>,
    pub restore: Option<Response>,
}

impl RowOutcome {
    pub fn ticked(&self) -> bool {
        self.checkbox.as_ref().is_some_and(Response::clicked)
    }

    pub fn restored(&self) -> bool {
        self.restore.as_ref().is_some_and(Response::clicked)
    }
}

pub fn entry_row(
    ui: &mut Ui,
    id_salt: impl Hash + Copy + std::fmt::Debug,
    spec: RowSpec<'_>,
) -> RowOutcome {
    let (rect, row) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), theme::ROW_H),
        Sense::hover(),
    );
    let hovered = row.hovered();
    let painter = ui.painter().clone();
    let radius = CornerRadius::same(theme::radius::MD);

    if spec.hover_fill && hovered {
        painter.rect_filled(rect, radius, theme::HOVER);
    }

    let mut checkbox_response = None;
    if spec.checkbox {
        let box_rect = Rect::from_min_size(
            egui::pos2(
                rect.left() + space::S12,
                rect.center().y - theme::CHECKBOX / 2.0,
            ),
            egui::Vec2::splat(theme::CHECKBOX),
        );
        let hit = Rect::from_min_max(
            egui::pos2(rect.left(), rect.top()),
            egui::pos2(rect.left() + theme::MIN_TARGET, rect.bottom()),
        );
        checkbox_response = Some(checkbox::checkbox(
            ui,
            (id_salt, "checkbox"),
            box_rect,
            hit,
            spec.done,
        ));
    }

    let show_restore = spec.restore && hovered;
    let mut restore_response = None;
    let meta_right = if show_restore {
        rect.right() - space::S12 - space::S32 - space::S8
    } else {
        rect.right() - space::S12
    };

    let meta_spec = Spec::new(
        theme::regular(theme::META),
        theme::META.line,
        theme::TEXT_SUBTLE,
    );
    let meta_width = text::width(&painter, &meta_spec, spec.meta);
    let meta_rect = Rect::from_min_max(
        egui::pos2(rect.left() + space::S12, rect.top()),
        egui::pos2(meta_right, rect.bottom()),
    );
    text::draw(
        &painter,
        meta_rect,
        Align2::RIGHT_CENTER,
        &meta_spec,
        spec.meta,
    );

    let text_rect = Rect::from_min_max(
        egui::pos2(
            rect.left() + space::S12 + theme::CHECKBOX + space::S12,
            rect.top(),
        ),
        egui::pos2(
            (meta_right - meta_width - space::S12).max(rect.left() + 60.0),
            rect.bottom(),
        ),
    );
    let text_color = if spec.done {
        theme::TEXT_MUTED
    } else {
        theme::TEXT
    };
    let mut text_spec = Spec::new(theme::regular(theme::BODY), theme::BODY.line, text_color);
    if spec.done {
        text_spec = text_spec.strike();
    }
    text::draw(
        &painter,
        text_rect,
        Align2::LEFT_CENTER,
        &text_spec,
        spec.text,
    );

    if show_restore {
        let button = Rect::from_min_size(
            egui::pos2(
                rect.right() - space::S12 - space::S32,
                rect.center().y - space::S16,
            ),
            egui::Vec2::new(space::S32, space::S32),
        );
        let hit = Rect::from_min_max(
            egui::pos2(button.left() - 6.0, rect.top()),
            egui::pos2(button.right() + 6.0, rect.bottom()),
        );
        let response = ui.interact(
            hit,
            ui.scope_id().with((id_salt, "restore")),
            Sense::click(),
        );
        let restore_color = if response.hovered() {
            painter.rect_filled(
                button,
                CornerRadius::same(theme::radius::SM),
                theme::SELECTED,
            );
            theme::TEXT
        } else {
            theme::TEXT_MUTED
        };
        Icon::Restore.paint(
            ui,
            Rect::from_center_size(button.center(), egui::Vec2::splat(theme::ICON)),
            restore_color,
        );
        restore_response = Some(response.on_hover_cursor(CursorIcon::PointingHand));
    }

    RowOutcome {
        row,
        checkbox: checkbox_response,
        restore: restore_response,
    }
}
