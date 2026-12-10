//! Slider component. The design set has no slider, so this follows its rules:
//! 4 px track, 12 px handle, primary fill for the active portion, no shadows,
//! and a track that stays visible on the card surface.

use std::hash::Hash;
use std::ops::RangeInclusive;

use egui::{Align2, CornerRadius, CursorIcon, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::text::{self, Spec};
use crate::theme::{self, space};

pub struct SliderSpec<'a> {
    pub range: RangeInclusive<f32>,
    pub step: f32,
    pub suffix: &'a str,
}

/// Paints a slider plus its value label. The label sits inside the widget so
/// rows line up; the track keeps a margin for the handle at both ends.
pub fn slider(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    width: f32,
    value: &mut f32,
    spec: SliderSpec<'_>,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(width, space::S24), Sense::hover());
    let response = ui.interact(rect, ui.scope_id().with(id_salt), Sense::click_and_drag());

    let label_w = 64.0;
    let track = Rect::from_min_max(
        pos2(rect.left() + 8.0, rect.center().y - 2.0),
        pos2(
            rect.right() - label_w - space::S8 - 8.0,
            rect.center().y + 2.0,
        ),
    );
    let (min, max) = (*spec.range.start(), *spec.range.end());
    let step = spec.step.max(f32::EPSILON);

    let mut changed = false;
    if let Some(pointer) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        let t = ((pointer.x - track.left()) / track.width()).clamp(0.0, 1.0);
        let raw = min + t * (max - min);
        *value = (raw / step).round() * step;
        changed = true;
    }
    if response.clicked() {
        response.request_focus();
    }

    if response.has_focus() {
        let (left, right) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
            )
        });
        if left {
            *value -= step;
            changed = true;
        }
        if right {
            *value += step;
            changed = true;
        }
    }
    *value = value.clamp(min, max);

    let painter = ui.painter();
    let rounded = CornerRadius::same(theme::radius::SM);
    painter.rect_filled(track, rounded, theme::p().selected);
    painter.rect_stroke(
        track,
        rounded,
        Stroke::new(1.0, theme::p().border),
        StrokeKind::Inside,
    );

    let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
    let handle_x = track.left() + t * track.width();
    let filled = Rect::from_min_max(track.min, pos2(handle_x, track.max.y));
    if filled.width() > 0.5 {
        painter.rect_filled(filled, rounded, theme::p().primary);
    }

    let handle = pos2(handle_x, track.center().y);
    // A ring in the surface color keeps the solid handle readable over the
    // filled portion of the track.
    painter.circle_filled(handle, 7.0, theme::p().surface);
    painter.circle_filled(handle, 5.5, theme::p().primary);

    if response.has_focus() {
        painter.rect_stroke(
            Rect::from_min_max(
                pos2(track.left() - 6.0, rect.center().y - 12.0),
                pos2(track.right() + 6.0, rect.center().y + 12.0),
            ),
            rounded,
            Stroke::new(theme::FOCUS_STROKE, theme::p().focus),
            StrokeKind::Outside,
        );
    }

    let label = format!("{:.1}{}", *value, spec.suffix);
    let label_spec = Spec::new(
        theme::regular(theme::summary()),
        theme::summary().line,
        theme::p().text_muted,
    );
    text::draw(
        painter,
        Rect::from_min_max(pos2(rect.right() - label_w, rect.top()), rect.max),
        Align2::RIGHT_CENTER,
        &label_spec,
        &label,
    );

    response.on_hover_cursor(CursorIcon::PointingHand);
    changed
}
