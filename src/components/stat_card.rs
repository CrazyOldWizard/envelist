//! Stat card component: 172×100, surface, radius 12, 16 padding, 4 gap.

use egui::{Align2, CornerRadius, Rect, Ui};

use crate::text::{self, Spec};
use crate::theme::{self, space};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Success,
    Danger,
    Subtle,
}

impl Tone {
    fn color(self) -> egui::Color32 {
        match self {
            Tone::Success => theme::p().success_text,
            Tone::Danger => theme::p().danger_text,
            Tone::Subtle => theme::p().text_subtle,
        }
    }
}

pub fn stat_card(ui: &Ui, rect: Rect, label: &str, value: &str, meta: &str, tone: Tone) {
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(theme::radius::LG),
        theme::p().surface,
    );

    let wide = Rect::from_min_size(
        egui::pos2(rect.left() + space::S16, rect.top() + space::S16),
        egui::vec2(rect.width() - space::S32, space::S16),
    );
    let label_spec = Spec::new(
        theme::regular(theme::summary()),
        theme::summary().line,
        theme::p().text_muted,
    );
    text::draw(painter, wide, Align2::LEFT_CENTER, &label_spec, label);

    let value_rect = Rect::from_min_size(
        egui::pos2(rect.left() + space::S16, rect.top() + 36.0),
        egui::vec2(rect.width() - space::S32, 28.0),
    );
    let value_spec = Spec::new(
        theme::regular(theme::h2()),
        theme::h2().line,
        theme::p().text,
    );
    text::draw(painter, value_rect, Align2::LEFT_CENTER, &value_spec, value);

    let meta_rect = Rect::from_min_size(
        egui::pos2(rect.left() + space::S16, rect.top() + 68.0),
        egui::vec2(rect.width() - space::S32, space::S16),
    );
    let meta_spec = Spec::new(
        theme::regular(theme::summary()),
        theme::summary().line,
        tone.color(),
    );
    text::draw(painter, meta_rect, Align2::LEFT_CENTER, &meta_spec, meta);
}
