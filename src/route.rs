//! The four routes. The rail is the only navigation.

use crate::components::icon::Icon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Todo,
    Notes,
    Archived,
    Reports,
}

impl Route {
    pub const ALL: [Route; 4] = [Route::Todo, Route::Notes, Route::Archived, Route::Reports];

    pub fn title(self) -> &'static str {
        match self {
            Route::Todo => "Todo",
            Route::Notes => "Notes",
            Route::Archived => "Archived",
            Route::Reports => "Reports",
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            Route::Todo => "/todo",
            Route::Notes => "/notes",
            Route::Archived => "/archived",
            Route::Reports => "/reports",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Route::Todo => Icon::Todo,
            Route::Notes => Icon::Notes,
            Route::Archived => Icon::Archive,
            Route::Reports => Icon::Reports,
        }
    }

    pub fn entry_kind(self) -> Option<crate::model::Kind> {
        match self {
            Route::Todo => Some(crate::model::Kind::Todo),
            Route::Notes => Some(crate::model::Kind::Note),
            Route::Archived | Route::Reports => None,
        }
    }

    pub fn placeholder(self) -> &'static str {
        match self {
            Route::Todo => "Add an entry…",
            Route::Notes => "Write a note…",
            Route::Archived => "Search archive…",
            Route::Reports => "",
        }
    }

    pub fn action_label(self) -> &'static str {
        match self {
            Route::Todo => "Add",
            Route::Notes => "Save note",
            Route::Archived => "Clear filters",
            Route::Reports => "Run report",
        }
    }
}
