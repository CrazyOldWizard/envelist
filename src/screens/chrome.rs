//! Shared screen chrome: topbar, divider, list scroller, composer row and the
//! bottom hint bar. The rail is the only navigation, so every screen reuses this.

use std::hash::Hash;

use egui::{Align2, Layout, Rect, Ui, UiBuilder, pos2, vec2};

use crate::app::EnvelistApp;
use crate::components::button::{self, ButtonStyle};
use crate::components::input;
use crate::route::Route;
use crate::text::{self, Spec};
use crate::theme::{self, space};

pub fn topbar(ui: &Ui, content: Rect, title: &str, summary: &str, hint: &str) {
    let painter = ui.painter();
    let left = content.left() + theme::CONTENT_PAD_X;
    let right = content.right() - theme::CONTENT_PAD_X;
    let top = content.top() + theme::CONTENT_PAD_Y;

    let title_spec = Spec::new(
        theme::regular(theme::h2()),
        theme::h2().line,
        theme::p().text,
    );
    text::draw(
        painter,
        Rect::from_min_size(pos2(left, top), vec2(320.0, 28.0)),
        Align2::LEFT_CENTER,
        &title_spec,
        title,
    );

    let summary_spec = Spec::new(
        theme::regular(theme::summary()),
        theme::summary().line,
        theme::p().text_muted,
    );
    text::draw(
        painter,
        Rect::from_min_size(pos2(left, top + 32.0), vec2((right - left).max(0.0), 16.0)),
        Align2::LEFT_CENTER,
        &summary_spec,
        summary,
    );

    let hint_spec = Spec::new(
        theme::regular(theme::summary()),
        theme::summary().line,
        theme::p().text_subtle,
    );
    // Below this width the hint would collide with the title block.
    if content.width() >= 640.0 {
        text::draw(
            painter,
            Rect::from_min_max(
                pos2((right - 320.0).max(left), top),
                pos2(right, top + 48.0),
            ),
            Align2::RIGHT_CENTER,
            &hint_spec,
            hint,
        );
    }
}

/// The list well under the divider. Its height follows the window: everything
/// between `y` and the bottom hint bar.
pub fn list_rect(content: Rect, y: f32) -> Rect {
    let top = content.top() + y;
    let bottom = content.bottom() - theme::CONTENT_PAD_Y - 16.0 - space::S16;
    Rect::from_min_size(
        pos2(content.left() + theme::CONTENT_PAD_X, top),
        vec2(
            content.width() - theme::CONTENT_PAD_X * 2.0,
            (bottom - top).max(0.0),
        ),
    )
}

pub fn divider(ui: &Ui, content: Rect, y: f32) {
    let rect = Rect::from_min_size(
        pos2(content.left() + theme::CONTENT_PAD_X, y),
        vec2(
            content.width() - theme::CONTENT_PAD_X * 2.0,
            theme::HAIRLINE,
        ),
    );
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::ZERO, theme::p().border);
}

pub fn bottom_hint(ui: &Ui, content: Rect, hint: &str, error: Option<&str>) {
    let rect = Rect::from_min_size(
        pos2(
            content.left() + theme::CONTENT_PAD_X,
            content.bottom() - theme::CONTENT_PAD_Y - 16.0,
        ),
        vec2(content.width() - theme::CONTENT_PAD_X * 2.0, 16.0),
    );
    let (message, color) = match error {
        Some(error) => (error, theme::p().danger_text),
        None => (hint, theme::p().text_subtle),
    };
    let spec = Spec::new(
        theme::regular(theme::summary()),
        theme::summary().line,
        color,
    );
    text::draw(ui.painter(), rect, Align2::LEFT_CENTER, &spec, message);
}

/// Vertical scroller for the row list. Rows are 38 tall with a 4 px gap.
pub fn list<R>(
    ui: &mut Ui,
    rect: Rect,
    id_salt: impl Hash + std::fmt::Debug,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(egui::Align::Min)),
    );
    egui::ScrollArea::vertical()
        .id_salt(id_salt)
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
        .show(&mut child, |ui| {
            ui.spacing_mut().item_spacing.y = space::S4;
            add(ui)
        })
        .inner
}

pub struct ComposerOutcome {
    /// Height the composer occupies, so the divider and list can move down.
    pub height: f32,
}

/// Height of the notes composer: one row per newline, capped at six rows.
pub fn composer_height(text: &str) -> f32 {
    let rows = text.split('\n').count().clamp(1, 6);
    space::S8 * 2.0 + rows as f32 * theme::field().line
}

/// The row under the topbar: a full-width input plus its hugging action button.
impl EnvelistApp {
    pub(crate) fn composer_row(
        &mut self,
        ui: &mut Ui,
        content: Rect,
        route: Route,
    ) -> ComposerOutcome {
        let multiline = route == Route::Notes;
        let rows = self.composer.split('\n').count().clamp(1, 6);
        let height = if multiline {
            composer_height(&self.composer)
        } else {
            theme::FIELD_H
        };
        let row = Rect::from_min_size(
            pos2(content.left() + theme::CONTENT_PAD_X, content.top() + 84.0),
            vec2(content.width() - theme::CONTENT_PAD_X * 2.0, height),
        );
        let label = route.action_label();
        let width = button::hugging_width(ui, label, ButtonStyle::Primary);
        let button_rect = Rect::from_min_size(
            pos2(row.right() - width, row.top()),
            vec2(width, theme::FIELD_H),
        );
        let input_rect =
            Rect::from_min_max(row.min, pos2(button_rect.left() - space::S8, row.bottom()));

        let id_salt = ("composer", route.path());
        let outcome = if multiline {
            input::multiline_field(
                ui,
                id_salt,
                input_rect,
                &mut self.composer,
                route.placeholder(),
                self.focus_composer,
                rows,
            )
        } else {
            input::field(
                ui,
                id_salt,
                input_rect,
                &mut self.composer,
                route.placeholder(),
                self.focus_composer,
            )
        };
        self.focus_composer = false;
        self.text_focused = outcome.focused;

        let clicked = button::button(
            ui,
            ("composer-action", route.path()),
            button_rect,
            label,
            ButtonStyle::Primary,
            true,
        )
        .clicked();

        if outcome.escaped {
            self.composer.clear();
        } else if clicked && self.composer.trim().is_empty() {
            self.focus_composer = true;
        } else if outcome.submitted || clicked {
            self.submit_composer();
        }
        ComposerOutcome { height }
    }

    /// Archived's row: archive search plus the design's ghost "Clear filters".
    pub(crate) fn search_row(&mut self, ui: &mut Ui, content: Rect) {
        let row = Rect::from_min_size(
            pos2(content.left() + theme::CONTENT_PAD_X, content.top() + 84.0),
            vec2(content.width() - theme::CONTENT_PAD_X * 2.0, theme::FIELD_H),
        );
        let label = Route::Archived.action_label();
        let width = button::hugging_width(ui, label, ButtonStyle::Ghost);
        let button_rect = Rect::from_min_size(
            pos2(row.right() - width, row.top()),
            vec2(width, row.height()),
        );
        let input_rect =
            Rect::from_min_max(row.min, pos2(button_rect.left() - space::S8, row.bottom()));

        let outcome = input::field(
            ui,
            "archive-search",
            input_rect,
            &mut self.archived_query,
            Route::Archived.placeholder(),
            self.focus_search,
        );
        self.focus_search = false;
        self.text_focused = outcome.focused;
        if outcome.escaped {
            self.archived_query.clear();
        }

        let clicked = button::button(
            ui,
            "archive-clear",
            button_rect,
            label,
            ButtonStyle::Ghost,
            !self.archived_query.trim().is_empty(),
        )
        .clicked();
        if clicked {
            self.archived_query.clear();
            self.focus_search = true;
        }
    }
}
