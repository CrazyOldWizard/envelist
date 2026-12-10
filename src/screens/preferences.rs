//! Preferences as a page in the content area, reached from the gear in the rail.
//!
//! It uses the same topbar, padding, divider and scroll well as the four lists,
//! so it reads as part of the app rather than a floating dialog.

use egui::{Align, Color32, Layout, Rect, RichText, ScrollArea, Sense, Ui, pos2, vec2};

use crate::app::EnvelistApp;
use crate::components::button::{self, ButtonStyle};
use crate::components::slider;
use crate::screens::chrome;
use crate::settings::Clock;
use crate::theme::{self, space};

pub fn screen(app: &mut EnvelistApp, ui: &mut Ui, content: Rect) {
    if app.font_families.is_none() {
        app.font_families = Some(crate::settings::system_families());
    }

    chrome::topbar(
        ui,
        content,
        "Preferences",
        "Saved automatically to settings.json",
        "Esc closes",
    );
    chrome::divider(ui, content, content.top() + 84.0);

    let body = chrome::list_rect(content, 101.0);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(body)
            .layout(Layout::top_down(Align::Min)),
    );
    ScrollArea::vertical()
        .id_salt("preferences-body")
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            appearance(app, ui);
            ui.add_space(space::S16);
            window_section(app, ui);
            ui.add_space(space::S16);
            colors(app, ui);
            ui.add_space(space::S16);
            footer(app, ui);
        });

    done_button(app, ui, content);
    chrome::bottom_hint(
        ui,
        content,
        "Click a tab to go back · reset buttons undo everything here",
        app.store.last_error(),
    );
}

/// A bordered card, one per preference group.
fn section<R>(ui: &mut Ui, title: &str, detail: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let frame = egui::Frame::NONE
        .fill(theme::p().surface)
        .stroke(theme::hairline(theme::p().border))
        .corner_radius(egui::CornerRadius::same(theme::radius::LG))
        .inner_margin(egui::Margin::same(space::S16 as i8));
    frame
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            heading(ui, title, detail);
            add(ui)
        })
        .inner
}

fn heading(ui: &mut Ui, text: &str, detail: &str) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(text)
                .font(theme::semibold(theme::label()))
                .color(theme::p().text),
        );
        ui.add_space(space::S8);
        ui.label(
            RichText::new(detail)
                .font(theme::regular(theme::summary()))
                .color(theme::p().text_subtle),
        );
    });
    ui.add_space(space::S8);
}

fn caption(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::regular(theme::summary()))
            .color(theme::p().text_muted),
    );
}

/// Fixed-width label column so controls line up down the page.
fn field_label(ui: &mut Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(140.0, 20.0), Sense::hover());
    let spec = crate::text::Spec::new(
        theme::regular(theme::summary()),
        theme::summary().line,
        theme::p().text_muted,
    );
    crate::text::draw(ui.painter(), rect, egui::Align2::LEFT_CENTER, &spec, text);
}

fn appearance(app: &mut EnvelistApp, ui: &mut Ui) {
    section(ui, "Appearance", "type, font and clock", |ui| {
        ui.horizontal(|ui| {
            field_label(ui, "Size");
            let changed = slider::slider(
                ui,
                "body-size",
                300.0,
                &mut app.settings.body_size,
                slider::SliderSpec {
                    range: theme::MIN_BODY..=theme::MAX_BODY,
                    step: 0.5,
                    suffix: " px",
                },
            );
            if changed {
                app.theme_dirty = true;
                app.settings_dirty = true;
            }
        });

        ui.add_space(space::S8);
        ui.horizontal(|ui| {
            field_label(ui, "Font");
            let current = app
                .settings
                .font_family
                .clone()
                .unwrap_or_else(|| "Bundled Inter".to_owned());
            let families = app.font_families.clone().unwrap_or_default();
            let mut chosen: Option<Option<String>> = None;
            egui::ComboBox::from_id_salt("font-family")
                .width(280.0)
                .selected_text(current)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(app.settings.font_family.is_none(), "Bundled Inter")
                        .clicked()
                    {
                        chosen = Some(None);
                    }
                    ScrollArea::vertical()
                        .id_salt("font-family-list")
                        .max_height(260.0)
                        .show(ui, |ui| {
                            for name in &families {
                                let selected =
                                    app.settings.font_family.as_deref() == Some(name.as_str());
                                if ui.selectable_label(selected, name).clicked() {
                                    chosen = Some(Some(name.clone()));
                                }
                            }
                        });
                });
            if let Some(chosen) = chosen {
                choose_font(app, chosen);
            }
            if app.font_error {
                ui.add_space(space::S8);
                ui.label(
                    RichText::new("That font could not be loaded")
                        .font(theme::regular(theme::summary()))
                        .color(theme::p().danger_text),
                );
            }
        });
        ui.add_space(space::S4);
        caption(
            ui,
            "Any family installed on this machine. The bundled Inter is used by default.",
        );

        ui.add_space(space::S12);
        ui.horizontal(|ui| {
            field_label(ui, "Clock");
            for (clock, label) in [
                (Clock::TwelveHour, "12-hour"),
                (Clock::TwentyFourHour, "24-hour"),
            ] {
                let active = app.settings.clock == clock;
                let style = if active {
                    ButtonStyle::Primary
                } else {
                    ButtonStyle::Secondary
                };
                let width = button::hugging_width(ui, label, style);
                let (rect, _) = ui.allocate_exact_size(vec2(width, theme::FIELD_H), Sense::hover());
                let clicked =
                    button::button(ui, ("clock", label), rect, label, style, true).clicked();
                if clicked && !active {
                    app.settings.clock = clock;
                    app.settings_dirty = true;
                }
                ui.add_space(space::S8);
            }
        });
        ui.add_space(space::S4);
        caption(ui, "Archived entries show times in this format.");
    });
}

fn choose_font(app: &mut EnvelistApp, family: Option<String>) {
    app.settings.font_family = family;
    app.font_faces = None;
    app.theme_dirty = true;
    app.settings_dirty = true;
}

/// A labelled checkbox using the app's Checkbox component, so Preferences and
/// the Todo list show the same control.
fn toggle(ui: &mut Ui, id_salt: &'static str, label: &str, value: &mut bool) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(360.0, 24.0), Sense::hover());
    let box_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - 9.0),
        vec2(theme::CHECKBOX, theme::CHECKBOX),
    );
    let hit = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.center().y - 22.0),
        egui::pos2(rect.right(), rect.center().y + 22.0),
    );
    let response = crate::components::checkbox::checkbox(ui, id_salt, box_rect, hit, *value);
    let spec = crate::text::Spec::new(
        theme::regular(theme::body()),
        theme::body().line,
        theme::p().text,
    );
    crate::text::draw(
        ui.painter(),
        egui::Rect::from_min_max(egui::pos2(rect.left() + 28.0, rect.top()), rect.max),
        egui::Align2::LEFT_CENTER,
        &spec,
        label,
    );
    if response.clicked() {
        *value = !*value;
        return true;
    }
    false
}

fn window_section(app: &mut EnvelistApp, ui: &mut Ui) {
    section(ui, "Window", "placement and stacking", |ui| {
        ui.horizontal(|ui| {
            field_label(ui, "Stay on top");
            let toggled = toggle(
                ui,
                "stay-on-top",
                "Keep this window above others",
                &mut app.settings.always_on_top,
            );
            if toggled {
                app.settings_dirty = true;
                let level = if app.settings.always_on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                };
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            }
        });
        ui.add_space(space::S8);
        ui.horizontal(|ui| {
            field_label(ui, "Placement");
            if ui.button("Center on this screen").clicked() {
                let size = ui
                    .ctx()
                    .input(|i| i.viewport().inner_rect.map(|r| r.size()))
                    .unwrap_or(vec2(theme::APP_W, theme::APP_H));
                let (x, y) = crate::settings::center_of_primary(size.x, size.y);
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
            }
        });
        caption(
            ui,
            "Size and position are restored on the next start. If the monitor is gone, the window re-centers on the main display.",
        );
    });
}

fn colors(app: &mut EnvelistApp, ui: &mut Ui) {
    section(ui, "Colors", "every token in the theme", |ui| {
        let gap = space::S24;
        let column = ((ui.available_width() - gap) / 2.0).max(240.0);
        for pair in theme::TOKENS.chunks(2) {
            ui.horizontal(|ui| {
                swatch(app, ui, pair[0].0, pair[0].1, column);
                if let Some(&(key, label)) = pair.get(1) {
                    ui.add_space(gap);
                    swatch(app, ui, key, label, column);
                }
            });
            ui.add_space(space::S8);
        }
        ui.add_space(space::S8);
        if ui.button("Reset colors").clicked() {
            app.settings.colors.clear();
            app.theme_dirty = true;
            app.settings_dirty = true;
        }
        caption(
            ui,
            "Unset tokens use the design defaults; overrides are stored as hex in settings.json.",
        );
    });
}

fn swatch(app: &mut EnvelistApp, ui: &mut Ui, key: &str, label: &str, width: f32) {
    let current = app
        .settings
        .colors
        .get(key)
        .and_then(|hex| theme::parse_hex(hex))
        .unwrap_or_else(|| app.settings.palette().get(key));
    let mut color: Color32 = current;
    ui.allocate_ui_with_layout(
        vec2(width, 24.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            let response = egui::color_picker::color_edit_button_srgba(
                ui,
                &mut color,
                egui::color_picker::Alpha::Opaque,
            );
            if response.changed() {
                app.settings
                    .colors
                    .insert(key.to_owned(), theme::Palette::hex(color));
                app.theme_dirty = true;
                app.settings_dirty = true;
            }
            ui.add_space(space::S12);
            // A fixed hex column keeps the value clear of the next swatch.
            let hex_width = 64.0;
            let label_width = (width - response.rect.width() - space::S12 - hex_width).max(60.0);
            ui.allocate_ui_with_layout(
                vec2(label_width, 24.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(
                        RichText::new(label)
                            .font(theme::regular(theme::summary()))
                            .color(theme::p().text),
                    );
                },
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(theme::Palette::hex(current))
                        .font(theme::mono(theme::code()))
                        .color(theme::p().text_subtle),
                );
            });
        },
    );
}

fn footer(app: &mut EnvelistApp, ui: &mut Ui) {
    section(ui, "Reset", "put everything back", |ui| {
        if ui.button("Reset all preferences").clicked() {
            app.settings.reset_look();
            app.settings.window = None;
            app.settings.rail_collapsed = false;
            app.font_faces = None;
            app.theme_dirty = true;
            app.settings_dirty = true;
        }
    });
}

/// Done is fixed at the bottom right, outside the scrolling body.
fn done_button(app: &mut EnvelistApp, ui: &mut Ui, content: Rect) {
    let label = "Done";
    let width = button::hugging_width(ui, label, ButtonStyle::Secondary);
    let rect = Rect::from_min_size(
        pos2(
            content.right() - theme::CONTENT_PAD_X - width,
            content.bottom() - theme::CONTENT_PAD_Y - theme::FIELD_H,
        ),
        vec2(width, theme::FIELD_H),
    );
    if button::button(
        ui,
        "preferences-done",
        rect,
        label,
        ButtonStyle::Secondary,
        true,
    )
    .clicked()
    {
        app.show_preferences = false;
    }
}
