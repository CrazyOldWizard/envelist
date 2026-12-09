//! Archived route: read-only rows, restore on hover, permanent delete by key.
//! Archiving is derived from `done`; this screen only filters by it.

use chrono::Local;
use egui::{Rect, Ui};

use crate::app::EnvelistApp;
use crate::components::entry_row::{self, RowSpec};
use crate::components::icon::Icon;
use crate::route::Route;
use crate::screens::{chrome, empty_state};
use crate::time_fmt;

struct ArchivedRow {
    id: String,
    text: String,
    meta: String,
}

impl EnvelistApp {
    pub(crate) fn screen_archived(&mut self, ui: &mut Ui, content: Rect) {
        let now = Local::now();
        let total = self.archived_count();

        chrome::topbar(
            ui,
            content,
            Route::Archived.title(),
            &self.archived_summary(),
            &format!("{}K to search", crate::platform::MOD),
        );
        self.search_row(ui, content);
        chrome::divider(ui, content, content.top() + 136.0);

        let rows = self.archived_rows(now);
        let area = chrome::list_rect(content, 153.0, 475.0);
        self.hovered_archived = None;

        if rows.is_empty() {
            if total == 0 {
                empty_state::empty_state(
                    ui,
                    area,
                    Icon::Archive,
                    "Nothing archived yet",
                    "Entries you tick off land here, so the open list stays short.",
                );
            } else {
                empty_state::empty_state(
                    ui,
                    area,
                    Icon::Archive,
                    "No matches",
                    "No archived entries match this search.",
                );
            }
        } else {
            let mut hovered = None;
            let mut restore = None;
            chrome::list(ui, area, "archived-list", |ui| {
                for row in &rows {
                    let outcome = entry_row::entry_row(
                        ui,
                        ("archived", row.id.as_str()),
                        RowSpec {
                            text: &row.text,
                            meta: &row.meta,
                            checkbox: false,
                            done: true,
                            hover_fill: true,
                            restore: true,
                        },
                    );
                    if outcome.row.hovered() {
                        hovered = Some(row.id.clone());
                    }
                    if outcome.restored() {
                        restore = Some(row.id.clone());
                    }
                }
            });
            self.hovered_archived = hovered;
            if let Some(id) = restore {
                self.store.untick(&id);
            }
        }

        chrome::bottom_hint(
            ui,
            content,
            &format!(
                "{}Shift+R restore · {} delete permanently",
                crate::platform::MOD,
                crate::platform::DELETE
            ),
            self.store.last_error(),
        );
    }

    fn archived_rows(&self, now: chrono::DateTime<Local>) -> Vec<ArchivedRow> {
        let query = self.archived_query.trim().to_lowercase();
        let mut archived: Vec<_> = self
            .store
            .entries()
            .iter()
            .filter(|entry| entry.is_archived())
            .collect();
        archived.sort_by_key(|entry| std::cmp::Reverse(entry.done_at));

        archived
            .into_iter()
            .filter(|entry| query.is_empty() || entry.text.to_lowercase().contains(&query))
            .map(|entry| ArchivedRow {
                id: entry.id.clone(),
                text: entry.text.clone(),
                meta: entry
                    .done_at
                    .map(|done_at| time_fmt::done_meta(done_at, now))
                    .unwrap_or_default(),
            })
            .collect()
    }
}
