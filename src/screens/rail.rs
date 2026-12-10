//! Left rail: brand, the four tabs (the only navigation) and a live footer.

use egui::{Align2, CornerRadius, Rect, Sense, Ui, pos2, vec2};

use crate::app::EnvelistApp;
use crate::components::icon::Icon;
use crate::components::tab;
use crate::route::Route;
use crate::text::{self, Spec};
use crate::theme::{self, space};

impl EnvelistApp {
    pub(crate) fn rail(&mut self, ui: &Ui, rect: Rect) -> Option<Route> {
        let painter = ui.painter();

        let logo = Rect::from_min_size(
            pos2(rect.left() + space::S16, rect.top() + space::S20),
            vec2(22.0, 22.0),
        );
        painter.rect_filled(
            logo,
            CornerRadius::same(theme::radius::SM),
            theme::p().primary,
        );
        Icon::Check.paint(
            ui,
            Rect::from_center_size(logo.center(), vec2(14.0, 14.0)),
            theme::p().on_primary,
        );

        let wordmark = Spec::new(
            theme::semibold(theme::body()),
            theme::body().line,
            theme::p().text,
        );
        text::draw(
            painter,
            Rect::from_min_size(
                pos2(rect.left() + 46.0, rect.top() + 21.0),
                vec2(120.0, 20.0),
            ),
            Align2::LEFT_CENTER,
            &wordmark,
            "Envelist",
        );

        let mut clicked = None;
        for (index, route) in Route::ALL.iter().enumerate() {
            let top = rect.top() + 54.0 + index as f32 * 40.0;
            let tab_rect = Rect::from_min_size(
                pos2(rect.left() + space::S8, top),
                vec2(theme::TAB_W, theme::TAB_H),
            );
            // Tabs tile with the 4 px gap: the hit area grows 2 px each way.
            let hit = Rect::from_min_max(
                pos2(tab_rect.left(), tab_rect.top() - 2.0),
                pos2(tab_rect.right(), tab_rect.bottom() + 2.0),
            );
            let response = tab::tab(
                ui,
                ("rail-tab", index),
                tab_rect,
                hit,
                route.icon(),
                route.title(),
                *route == self.route,
            );
            if response.clicked() {
                clicked = Some(*route);
            }
        }

        let gear_box = Rect::from_min_size(
            pos2(rect.left() + space::S8, rect.bottom() - space::S48),
            vec2(32.0, 32.0),
        );
        let gear = ui.interact(gear_box, ui.scope_id().with("settings"), Sense::click());
        if gear.hovered() {
            painter.rect_filled(
                gear_box,
                CornerRadius::same(theme::radius::SM),
                theme::p().hover,
            );
        }
        Icon::Settings.paint(
            ui,
            Rect::from_center_size(gear_box.center(), vec2(theme::ICON, theme::ICON)),
            if gear.hovered() || self.show_preferences {
                theme::p().text
            } else {
                theme::p().text_muted
            },
        );
        if gear.clicked() {
            self.show_preferences = !self.show_preferences;
        }
        gear.on_hover_cursor(egui::CursorIcon::PointingHand);

        let footer = Spec::new(
            theme::regular(theme::summary()),
            theme::summary().line,
            theme::p().text_subtle,
        );
        text::draw(
            painter,
            Rect::from_min_size(
                pos2(rect.left() + space::S48, rect.bottom() - 36.0),
                vec2(rect.width() - space::S48 - space::S8, 16.0),
            ),
            Align2::LEFT_CENTER,
            &footer,
            &self.rail_footer(),
        );

        clicked
    }
}
