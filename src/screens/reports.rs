//! Reports route: period select, four counters, completed-per-day chart, CSV.

use chrono::{Local, NaiveDate, Utc};
use egui::{
    Align2, CornerRadius, CursorIcon, Layout, Rect, Sense, StrokeKind, Ui, UiBuilder, pos2, vec2,
};

use crate::app::EnvelistApp;
use crate::components::button::{self, ButtonStyle};
use crate::components::icon::Icon;
use crate::components::stat_card::{self, Tone};
use crate::reports::{self, DayCount, Period, Report};
use crate::route::Route;
use crate::screens::chrome;
use crate::text::{self, Spec};
use crate::theme::{self, space};
use crate::time_fmt;

impl EnvelistApp {
    pub(crate) fn screen_reports(&mut self, ui: &mut Ui, content: Rect) {
        let now = Local::now();
        self.text_focused = false;
        if self.report_run_at.is_none() {
            self.report_run_at = Some(now);
        }
        let run_at = self.report_run_at.unwrap_or(now);
        let run_label = time_fmt::relative(run_at.with_timezone(&Utc), now.with_timezone(&Utc));
        let summary = format!("{} · run {}", self.period.label(), run_label);
        chrome::topbar(
            ui,
            content,
            Route::Reports.title(),
            &summary,
            &format!("{} to search", crate::platform::shortcut("K")),
        );

        let left = content.left() + theme::CONTENT_PAD_X;
        let width = content.width() - theme::CONTENT_PAD_X * 2.0;
        let row = Rect::from_min_size(pos2(left, content.top() + 84.0), vec2(width, 38.0));

        let period_rect = Rect::from_min_size(row.min, vec2(220.0, 38.0));
        if let Some(period) = period_select(ui, period_rect, self.period) {
            self.period = period;
            self.report_run_at = Some(Local::now());
        }

        let run_label = Route::Reports.action_label();
        let run_width = button::hugging_width(ui, run_label, ButtonStyle::Primary);
        let run_rect = Rect::from_min_size(
            pos2(row.right() - run_width, row.top() + 1.0),
            vec2(run_width, theme::FIELD_H),
        );
        let export_label = "Export CSV";
        let export_width = button::hugging_width(ui, export_label, ButtonStyle::Secondary);
        let export_rect = Rect::from_min_size(
            pos2(run_rect.left() - space::S8 - export_width, row.top() + 1.0),
            vec2(export_width, theme::FIELD_H),
        );

        if button::button(
            ui,
            "reports-run",
            run_rect,
            run_label,
            ButtonStyle::Primary,
            true,
        )
        .clicked()
        {
            self.report_run_at = Some(Local::now());
        }
        let export_clicked = button::button(
            ui,
            "reports-export",
            export_rect,
            export_label,
            ButtonStyle::Secondary,
            true,
        )
        .clicked();

        chrome::divider(ui, content, content.top() + 138.0);

        let report = reports::build(self.store.entries(), self.period, now);

        let gap = space::S12;
        let four_across = theme::STAT_CARD_W * 4.0 + gap * 3.0;
        let (columns, card_w) = if width >= four_across {
            (4usize, theme::STAT_CARD_W)
        } else if width >= theme::STAT_CARD_W * 2.0 + gap {
            (2, (width - gap) / 2.0)
        } else {
            (1, width)
        };
        let rows = 4_usize.div_ceil(columns);
        let cards_h = rows as f32 * theme::STAT_CARD_H + (rows as f32 - 1.0) * gap;
        // Everything below the divider, scrolled when the window is short.
        let body_top = content.top() + 155.0;
        let hint_top = content.bottom() - theme::CONTENT_PAD_Y - 16.0 - space::S16;
        let body = Rect::from_min_max(
            pos2(left, body_top),
            pos2(left + width, hint_top.max(body_top)),
        );
        let needed = cards_h + space::S4 + theme::CHART_CARD_H;

        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(body)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        egui::ScrollArea::vertical()
            .id_salt("reports-body")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let origin = ui.cursor().min;
                ui.allocate_exact_size(vec2(body.width(), needed), egui::Sense::hover());
                let cards_top = origin.y;
                for (index, (label, value, meta, tone)) in cards(&report).into_iter().enumerate() {
                    let column = index % columns;
                    let row = index / columns;
                    let rect = Rect::from_min_size(
                        pos2(
                            origin.x + column as f32 * (card_w + gap),
                            cards_top + row as f32 * (theme::STAT_CARD_H + gap),
                        ),
                        vec2(card_w, theme::STAT_CARD_H),
                    );
                    stat_card::stat_card(ui, rect, label, &value, &meta, tone);
                }
                let card = Rect::from_min_size(
                    pos2(origin.x, cards_top + cards_h + space::S4),
                    vec2(width, theme::CHART_CARD_H),
                );
                chart_card(ui, card, &report, now.date_naive());
            });

        chrome::bottom_hint(
            ui,
            content,
            &format!(
                "{} run report · export as CSV",
                crate::platform::shortcut("R")
            ),
            self.store.last_error(),
        );

        if export_clicked {
            self.export_csv(&report, Local::now());
        }
    }
}

fn cards(report: &Report) -> Vec<(&'static str, String, String, Tone)> {
    let open_meta = if report.open_older_than_week == 0 {
        "none older than a week".to_owned()
    } else {
        format!("{} older than a week", report.open_older_than_week)
    };
    vec![
        (
            "Completed",
            report.completed.to_string(),
            report.delta_line(report.completed, report.previous_completed),
            delta_tone(report.completed, report.previous_completed),
        ),
        (
            "Still open",
            report.still_open.to_string(),
            open_meta,
            Tone::Subtle,
        ),
        (
            "Notes written",
            report.notes_written.to_string(),
            report.delta_line(report.notes_written, report.previous_notes),
            delta_tone(report.notes_written, report.previous_notes),
        ),
        (
            "Avg. time to done",
            report
                .average_secs
                .map(time_fmt::duration_compact)
                .unwrap_or_else(|| "—".to_owned()),
            report.average_delta_line(),
            duration_tone(report.average_secs, report.previous_average_secs),
        ),
    ]
}

fn delta_tone(current: u32, previous: Option<u32>) -> Tone {
    match previous {
        Some(previous) if current > previous => Tone::Success,
        Some(previous) if current < previous => Tone::Danger,
        _ => Tone::Subtle,
    }
}

fn duration_tone(current: Option<i64>, previous: Option<i64>) -> Tone {
    match (current, previous) {
        (Some(current), Some(previous)) if current < previous => Tone::Success,
        (Some(current), Some(previous)) if current > previous => Tone::Danger,
        _ => Tone::Subtle,
    }
}

fn period_select(ui: &mut Ui, rect: Rect, current: Period) -> Option<Period> {
    let response = ui.interact(rect, ui.scope_id().with("period-select"), Sense::click());
    let painter = ui.painter();
    let radius = CornerRadius::same(theme::radius::MD);
    let open = egui::Popup::is_id_open(ui.ctx(), response.id);
    painter.rect(
        rect,
        radius,
        if open {
            theme::p().hover
        } else {
            theme::p().input
        },
        theme::hairline(theme::p().border),
        StrokeKind::Inside,
    );

    let spec = Spec::new(
        theme::regular(theme::body()),
        theme::field().line,
        theme::p().text,
    );
    text::draw(
        painter,
        Rect::from_min_max(
            pos2(rect.left() + space::S12, rect.top()),
            pos2(rect.right() - space::S12 - 20.0, rect.bottom()),
        ),
        Align2::LEFT_CENTER,
        &spec,
        current.label(),
    );

    Icon::Chevron
        .image(10.0, theme::ICON_STROKE, theme::p().text_muted)
        .paint_at(
            ui,
            Rect::from_min_size(
                pos2(rect.right() - space::S12 - 10.0, rect.center().y - 5.0),
                vec2(10.0, 10.0),
            ),
        );

    if response.has_focus() {
        painter.rect_stroke(
            rect,
            radius,
            egui::Stroke::new(theme::FOCUS_STROKE, theme::p().focus),
            StrokeKind::Inside,
        );
    }

    let mut chosen = None;
    egui::Popup::menu(&response)
        .width(rect.width())
        .frame(
            egui::Frame::NONE
                .fill(theme::p().surface_raised)
                .stroke(theme::hairline(theme::p().border))
                .corner_radius(egui::CornerRadius::same(theme::radius::MD))
                .inner_margin(egui::Margin::same(space::S4 as i8)),
        )
        .show(|ui| {
            for period in Period::ALL {
                if period_item(ui, period.label(), period == current) {
                    chosen = Some(period);
                    ui.close();
                }
            }
        });

    response.on_hover_cursor(CursorIcon::PointingHand);
    chosen
}

fn period_item(ui: &mut Ui, label: &str, selected: bool) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), space::S32), Sense::click());
    let painter = ui.painter();
    let radius = CornerRadius::same(theme::radius::SM);
    if response.hovered() {
        painter.rect_filled(rect, radius, theme::p().hover);
    }
    let spec = Spec::new(
        theme::regular(theme::body()),
        theme::body().line,
        theme::p().text,
    );
    let check_space = if selected { space::S24 } else { 0.0 };
    text::draw(
        painter,
        Rect::from_min_max(
            pos2(rect.left() + space::S8, rect.top()),
            pos2(rect.right() - space::S8 - check_space, rect.bottom()),
        ),
        Align2::LEFT_CENTER,
        &spec,
        label,
    );
    if selected {
        Icon::Check.paint(
            ui,
            Rect::from_center_size(
                pos2(
                    rect.right() - space::S12 - theme::ICON / 2.0,
                    rect.center().y,
                ),
                vec2(theme::ICON, theme::ICON),
            ),
            theme::p().primary,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

fn chart_card(ui: &mut Ui, card: Rect, report: &Report, today: NaiveDate) {
    let painter = ui.painter();
    painter.rect_filled(
        card,
        CornerRadius::same(theme::radius::LG),
        theme::p().surface,
    );

    let title = Spec::new(
        theme::semibold(theme::title_small()),
        theme::title_small().line,
        theme::p().text,
    );
    text::draw(
        painter,
        Rect::from_min_size(
            pos2(card.left() + space::S16, card.top() + space::S16),
            vec2(400.0, 20.0),
        ),
        Align2::LEFT_CENTER,
        &title,
        "Completed per day",
    );

    let total_spec = Spec::new(
        theme::regular(theme::summary()),
        theme::summary().line,
        theme::p().text_subtle,
    );
    text::draw(
        painter,
        Rect::from_min_max(
            pos2(card.right() - space::S16 - 200.0, card.top() + space::S16),
            pos2(card.right() - space::S16, card.top() + 36.0),
        ),
        Align2::RIGHT_CENTER,
        &total_spec,
        &format!("{} total", report.total_completed()),
    );

    let chart_rect = Rect::from_min_size(
        pos2(card.left() + space::S16, card.top() + 52.0),
        vec2(card.width() - space::S32, 120.0),
    );
    chart(ui, chart_rect, &report.days, today, report.period);
}

fn chart(ui: &mut Ui, rect: Rect, days: &[DayCount], today: NaiveDate, period: Period) {
    if days.is_empty() {
        return;
    }
    if days.len() > 31 {
        let column = 16.0;
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::left_to_right(egui::Align::Min)),
        );
        egui::ScrollArea::horizontal()
            .id_salt("chart-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let width = days.len() as f32 * column;
                let (area, _) = ui.allocate_exact_size(vec2(width, rect.height()), Sense::hover());
                paint_columns(ui, area, days, today, 12.0, 4.0, 7);
            });
    } else {
        let label_step = match period.days() {
            Some(7) => 1,
            Some(30) => 3,
            _ => 1,
        };
        paint_columns(ui, rect, days, today, 0.0, 0.0, label_step);
    }
}

fn paint_columns(
    ui: &Ui,
    area: Rect,
    days: &[DayCount],
    today: NaiveDate,
    bar_width: f32,
    gap: f32,
    label_step: usize,
) {
    let label_height = 16.0;
    let padding = 8.0;
    let bars_height = (area.height() - label_height - padding).max(0.0);
    let max = days.iter().map(|day| day.count).max().unwrap_or(0).max(1) as f32;
    let count = days.len();
    let fitted = bar_width <= 0.0;

    let bar = if fitted {
        ((area.width() - 4.0 * (count as f32 - 1.0)) / count as f32).clamp(2.0, 40.0)
    } else {
        bar_width
    };
    let spacing = if fitted {
        if count > 1 {
            (area.width() - bar) / (count as f32 - 1.0)
        } else {
            0.0
        }
    } else {
        bar + gap
    };
    let step = if label_step > 0 {
        label_step
    } else {
        ((60.0 / spacing.max(1.0)).ceil() as usize).max(1)
    };

    for (index, day) in days.iter().enumerate() {
        let x = area.left() + index as f32 * spacing;
        let height = (day.count as f32 / max) * bars_height;
        if height > 0.0 {
            let bar_rect = Rect::from_min_size(
                pos2(x, area.bottom() - label_height - padding - height),
                vec2(bar, height),
            );
            let color = if day.date == today {
                theme::p().primary
            } else {
                theme::p().selected
            };
            ui.painter()
                .rect_filled(bar_rect, CornerRadius::same(theme::radius::SM), color);
        }
        if index % step == 0 || index + 1 == count {
            let label_spec = Spec::new(
                theme::regular(theme::summary()),
                theme::summary().line,
                theme::p().text_subtle,
            );
            text::draw(
                ui.painter(),
                Rect::from_min_size(
                    pos2(x + bar / 2.0 - 30.0, area.bottom() - label_height),
                    vec2(60.0, label_height),
                ),
                Align2::CENTER_CENTER,
                &label_spec,
                &day.date.format("%a").to_string(),
            );
        }
    }
}
