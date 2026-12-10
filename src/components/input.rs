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
    field_impl(ui, id_salt, rect, text, placeholder, request_focus, None)
}

/// Multiline variant used by notes. Plain Enter submits; Shift+Enter inserts a
/// newline and the caller grows `rect` for the extra row.
pub fn multiline_field(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    rect: Rect,
    text: &mut String,
    placeholder: &str,
    request_focus: bool,
    rows: usize,
) -> Outcome {
    field_impl(
        ui,
        id_salt,
        rect,
        text,
        placeholder,
        request_focus,
        Some(rows),
    )
}

fn field_impl(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    rect: Rect,
    text: &mut String,
    placeholder: &str,
    request_focus: bool,
    multiline_rows: Option<usize>,
) -> Outcome {
    let id = ui.scope_id().with(id_salt);
    let painter = ui.painter().clone();
    let radius = CornerRadius::same(theme::radius::MD);

    painter.rect_filled(rect, radius, theme::p().input);

    // Consume plain Enter before the multiline editor sees it, so it submits
    // instead of inserting an empty line. Shift+Enter passes through.
    let submitted = multiline_rows.is_some() && consume_plain_enter(ui, id);

    let inner = rect.shrink2(egui::vec2(space::S12, space::S8));
    let layout = match multiline_rows {
        Some(_) => Layout::top_down(Align::Min),
        None => Layout::left_to_right(Align::Center),
    };
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(inner).layout(layout));
    let edit = match multiline_rows {
        Some(rows) => TextEdit::multiline(text)
            .desired_rows(rows)
            .desired_width(inner.width()),
        None => TextEdit::singleline(text)
            .desired_width(f32::INFINITY)
            .align(egui::Align2::LEFT_CENTER),
    }
    .id(id)
    .frame(egui::Frame::NONE)
    .margin(egui::Margin::ZERO)
    .font(theme::regular(theme::field()))
    .text_color(theme::p().text)
    .hint_text(
        RichText::new(placeholder)
            .font(theme::regular(theme::field()))
            .color(theme::p().text_subtle),
    );
    let response = child.add(edit);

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

    let submitted =
        submitted || (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
    let escaped = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape));

    Outcome {
        submitted,
        escaped,
        focused: response.has_focus(),
    }
}

/// Consumes a plain Enter key press for the focused field and reports it, so a
/// multiline editor submits instead of inserting a blank line. Shift+Enter is
/// left in the event queue for the editor.
pub fn consume_plain_enter(ui: &mut Ui, id: egui::Id) -> bool {
    if !ui.memory(|memory| memory.has_focus(id)) {
        return false;
    }
    ui.input_mut(|input| {
        let mut entered = false;
        input.events.retain(|event| {
            if let egui::Event::Key {
                key: egui::Key::Enter,
                pressed: true,
                modifiers,
                ..
            } = event
                && *modifiers == egui::Modifiers::NONE
            {
                entered = true;
                return false;
            }
            true
        });
        entered
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, Key, Modifiers, RawInput, pos2, vec2};

    fn frame(ctx: &Context, text: &mut String, events: Vec<Event>) -> Outcome {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 200.0))),
            events,
            ..Default::default()
        };
        let mut outcome = Outcome {
            submitted: false,
            escaped: false,
            focused: false,
        };
        let mut output = ctx.run_ui(input, |ui| {
            let rect = Rect::from_min_size(pos2(10.0, 10.0), vec2(300.0, 56.0));
            outcome = multiline_field(ui, "test-field", rect, text, "hint", true, 2);
        });
        output.textures_delta.clear();
        outcome
    }

    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn multiline_enter_submits_and_shift_enter_adds_a_line() {
        let ctx = Context::default();
        let mut text = String::new();
        frame(&ctx, &mut text, Vec::new());

        let entered = frame(&ctx, &mut text, vec![key(Key::Enter, Modifiers::NONE)]);
        assert!(entered.submitted);
        assert!(text.is_empty());

        let newline = frame(&ctx, &mut text, vec![key(Key::Enter, Modifiers::SHIFT)]);
        assert!(!newline.submitted);
        assert_eq!(text, "\n");
    }
}
