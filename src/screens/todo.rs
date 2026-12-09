//! Todo route: open todos plus the ticked row that lingers for 600 ms.

use chrono::{DateTime, Local, Utc};
use egui::{Rect, Ui};

use crate::app::EnvelistApp;
use crate::components::entry_row::{self, RowSpec};
use crate::components::icon::Icon;
use crate::route::Route;
use crate::screens::{chrome, empty_state};
use crate::time_fmt;

struct TodoRow {
    id: String,
    text: String,
    meta: String,
    done: bool,
}

impl EnvelistApp {
    pub(crate) fn screen_todo(&mut self, ui: &mut Ui, content: Rect) {
        let now = Utc::now();
        chrome::topbar(
            ui,
            content,
            Route::Todo.title(),
            &self.todo_summary(now),
            &format!("{}K search", crate::platform::MOD),
        );
        self.composer_row(ui, content, Route::Todo);
        chrome::divider(ui, content, content.top() + 136.0);

        let rows = self.todo_rows(now);
        let area = chrome::list_rect(content, 153.0, 475.0);

        if rows.is_empty() {
            empty_state::empty_state(
                ui,
                area,
                Icon::Todo,
                "Nothing to do",
                "Add your first entry above. Enter saves it and opens the next line.",
            );
        } else {
            let mut ticked = None;
            chrome::list(ui, area, "todo-list", |ui| {
                for row in &rows {
                    let outcome = entry_row::entry_row(
                        ui,
                        ("todo", row.id.as_str()),
                        RowSpec {
                            text: &row.text,
                            meta: &row.meta,
                            checkbox: true,
                            done: row.done,
                            hover_fill: !row.done,
                            restore: false,
                        },
                    );
                    if outcome.ticked() && !row.done {
                        ticked = Some(row.id.clone());
                    }
                }
            });
            if let Some(id) = ticked {
                self.tick(&id);
            }
        }

        chrome::bottom_hint(
            ui,
            content,
            &format!("Enter saves · {}Z undo tick", crate::platform::MOD),
            self.store.last_error(),
        );
    }

    fn todo_rows(&self, now: DateTime<Utc>) -> Vec<TodoRow> {
        let lingering = self.tick_linger.as_ref().map(|linger| linger.id.as_str());
        self.store
            .entries()
            .iter()
            .filter(|entry| {
                entry.kind.is_todo() && (!entry.done || Some(entry.id.as_str()) == lingering)
            })
            .map(|entry| TodoRow {
                id: entry.id.clone(),
                text: entry.text.clone(),
                meta: if entry.done {
                    entry
                        .done_at
                        .map(|done_at| time_fmt::done_meta(done_at, now.with_timezone(&Local)))
                        .unwrap_or_else(|| time_fmt::age(entry.created_at, now))
                } else {
                    time_fmt::age(entry.created_at, now)
                },
                done: entry.done,
            })
            .collect()
    }

    fn todo_summary(&self, now: DateTime<Utc>) -> String {
        let open = self
            .store
            .entries()
            .iter()
            .filter(|e| e.is_open_todo())
            .count();
        let today = now.with_timezone(&Local).date_naive();
        let done_today = self
            .store
            .entries()
            .iter()
            .filter_map(|entry| entry.done_at)
            .filter(|done_at| done_at.with_timezone(&Local).date_naive() == today)
            .count();
        format!("{open} open · {done_today} done today")
    }
}
