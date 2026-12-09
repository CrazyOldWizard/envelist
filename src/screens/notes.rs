//! Notes route: plain text rows, no checkbox, relative-time meta.

use chrono::{DateTime, Utc};
use egui::{Rect, Ui};

use crate::app::EnvelistApp;
use crate::components::entry_row::{self, RowSpec};
use crate::route::Route;
use crate::screens::chrome;
use crate::time_fmt;

struct NoteRow {
    id: String,
    text: String,
    meta: String,
}

impl EnvelistApp {
    pub(crate) fn screen_notes(&mut self, ui: &mut Ui, content: Rect) {
        let now = Utc::now();
        chrome::topbar(
            ui,
            content,
            Route::Notes.title(),
            &self.notes_summary(now),
            &format!("{}N new note", crate::platform::MOD),
        );
        self.composer_row(ui, content, Route::Notes);
        chrome::divider(ui, content, content.top() + 136.0);

        let rows = self.note_rows(now);
        let area = chrome::list_rect(content, 153.0, 475.0);

        // Notes have no designed empty state; the list simply stays empty.
        chrome::list(ui, area, "notes-list", |ui| {
            for row in &rows {
                entry_row::entry_row(
                    ui,
                    ("note", row.id.as_str()),
                    RowSpec {
                        text: &row.text,
                        meta: &row.meta,
                        checkbox: false,
                        done: false,
                        hover_fill: false,
                        restore: false,
                    },
                );
            }
        });

        chrome::bottom_hint(
            ui,
            content,
            &format!("Enter saves · {}N new note", crate::platform::MOD),
            self.store.last_error(),
        );
    }

    fn note_rows(&self, now: DateTime<Utc>) -> Vec<NoteRow> {
        self.store
            .entries()
            .iter()
            .filter(|entry| entry.kind == crate::model::Kind::Note)
            .map(|entry| NoteRow {
                id: entry.id.clone(),
                text: entry.text.clone(),
                meta: time_fmt::relative(entry.created_at, now),
            })
            .collect()
    }

    fn notes_summary(&self, now: DateTime<Utc>) -> String {
        let notes: Vec<_> = self
            .store
            .entries()
            .iter()
            .filter(|entry| entry.kind == crate::model::Kind::Note)
            .collect();
        if let Some(latest) = notes.first() {
            format!(
                "{} notes · edited {}",
                notes.len(),
                time_fmt::relative(latest.created_at, now)
            )
        } else {
            "0 notes · saved".to_owned()
        }
    }
}
