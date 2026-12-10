//! Input component: State = Default · Focus. The 1 px hairline is replaced by a
//! 2 px primary ring when focused, and the field keeps a 36 px box either way.

use std::hash::Hash;

use egui::{
    Align, CornerRadius, Layout, Rect, RichText, Stroke, StrokeKind, TextEdit, Ui, UiBuilder,
};

use crate::theme::{self, space};

pub struct Outcome {
    pub submitted: bool,
    pub escaped: bool,
    pub focused: bool,
}

pub fn field(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    rect: Rect,
    text: &mut String,
    placeholder: &str,
    request_focus: bool,
) -> Outcome {
    let id = ui.scope_id().with(id_salt);
    let painter = ui.painter().clone();
    let radius = CornerRadius::same(theme::radius::MD);

    painter.rect_filled(rect, radius, theme::p().input);

    let inner = rect.shrink2(egui::vec2(space::S12, space::S8));
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(inner)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let response = child.add(
        TextEdit::singleline(text)
            .id(id)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .font(theme::regular(theme::field()))
            .text_color(theme::p().text)
            .hint_text(
                RichText::new(placeholder)
                    .font(theme::regular(theme::field()))
                    .color(theme::p().text_subtle),
            )
            .desired_width(f32::INFINITY)
            .align(egui::Align2::LEFT_CENTER),
    );

    if request_focus {
        response.request_focus();
    }

    if response.has_focus() {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(theme::FOCUS_STROKE, theme::p().focus),
            StrokeKind::Inside,
        );
    }

    let submitted = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let escaped = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape));

    Outcome {
        submitted,
        escaped,
        focused: response.has_focus(),
    }
}
