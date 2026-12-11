//! Left rail: brand, the four tabs (the only navigation), a live footer and the
//! settings/collapse buttons. Collapses to icons only, 64 px wide.

use egui::{Align2, CornerRadius, CursorIcon, Rect, Sense, Ui, pos2, vec2};

use crate::app::EnvelistApp;
use crate::components::icon::Icon;
use crate::components::tab;
use crate::route::Route;
use crate::text::{self, Spec};
use crate::theme::{self, space};

impl EnvelistApp {
    pub(crate) fn rail(&mut self, ui: &Ui, rect: Rect) -> Option<Route> {
        let collapsed = self.settings.rail_collapsed;
        let painter = ui.painter();

        if collapsed {
            let logo = Rect::from_center_size(
                pos2(rect.center().x, rect.top() + space::S20 + 11.0),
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
        } else {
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
        }

        let mut clicked = None;
        for (index, route) in Route::ALL.iter().enumerate() {
            let top = rect.top() + 54.0 + index as f32 * 40.0;
            let tab_rect = if collapsed {
                Rect::from_min_size(
                    pos2(rect.center().x - theme::TAB_H / 2.0, top),
                    vec2(theme::TAB_H, theme::TAB_H),
                )
            } else {
                Rect::from_min_size(
                    pos2(rect.left() + space::S8, top),
                    vec2(theme::TAB_W, theme::TAB_H),
                )
            };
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
                (!collapsed).then_some(route.title()),
                *route == self.route && !self.show_preferences,
            );
            if response.clicked() {
                clicked = Some(*route);
            }
            if collapsed {
                response.on_hover_text(route.title());
            }
        }

        let buttons_y = rect.bottom() - space::S48;
        let gear_box = Rect::from_min_size(
            if collapsed {
                pos2(rect.center().x - 16.0, buttons_y)
            } else {
                pos2(rect.left() + space::S8, buttons_y)
            },
            vec2(32.0, 32.0),
        );
        let gear = ui.interact(gear_box, ui.scope_id().with("settings"), Sense::click());
        paint_icon_button(
            ui,
            gear_box,
            Icon::Settings,
            gear.hovered() || self.show_preferences,
            &gear,
        );
        if gear.clicked() {
            self.show_preferences = !self.show_preferences;
            self.show_search = false;
        }
        gear.on_hover_text("Preferences");

        let toggle_box = Rect::from_min_size(
            pos2(gear_box.left(), buttons_y - space::S40),
            vec2(32.0, 32.0),
        );
        let toggle = ui.interact(
            toggle_box,
            ui.scope_id().with("rail-collapse"),
            Sense::click(),
        );
        paint_icon_button(
            ui,
            toggle_box,
            Icon::Menu,
            toggle.hovered() || collapsed,
            &toggle,
        );
        if toggle.clicked() {
            self.settings.rail_collapsed = !collapsed;
            self.settings_dirty = true;
        }
        toggle.on_hover_text(if collapsed {
            "Expand the rail"
        } else {
            "Collapse the rail"
        });

        if !collapsed {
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
        }

        clicked
    }
}

fn paint_icon_button(ui: &Ui, rect: Rect, icon: Icon, active: bool, response: &egui::Response) {
    if response.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(theme::radius::SM),
            theme::p().hover,
        );
    }
    icon.paint(
        ui,
        Rect::from_center_size(rect.center(), vec2(theme::ICON, theme::ICON)),
        if active {
            theme::p().text
        } else {
            theme::p().text_muted
        },
    );
    response.clone().on_hover_cursor(CursorIcon::PointingHand);
}
