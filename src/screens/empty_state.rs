//! Designed empty states. Only Todo and Archived have one in the design set.

use egui::{Align2, CornerRadius, Rect, Ui, pos2, vec2};

use crate::components::icon::Icon;
use crate::text::{self, Spec};
use crate::theme;

pub fn empty_state(ui: &Ui, area: Rect, icon: Icon, title: &str, body: &str) {
    let rect = Rect::from_center_size(area.center(), vec2(area.width().min(672.0), 176.0));
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::ZERO, theme::SURFACE);

    icon.paint(
        ui,
        Rect::from_min_size(
            pos2(rect.center().x - 10.0, rect.top() + 40.0),
            vec2(20.0, 20.0),
        ),
        theme::TEXT_SUBTLE,
    );
    let title_spec = Spec::new(
        theme::semibold(theme::TITLE_SMALL),
        theme::TITLE_SMALL.line,
        theme::TEXT,
    );
    text::draw(
        painter,
        Rect::from_min_size(
            pos2(rect.left(), rect.top() + 68.0),
            vec2(rect.width(), 20.0),
        ),
        Align2::CENTER_CENTER,
        &title_spec,
        title,
    );

    let body_spec = Spec::new(
        theme::regular(theme::SUB),
        theme::SUB.line,
        theme::TEXT_MUTED,
    );
    text::draw_wrapped(
        painter,
        Rect::from_min_size(
            pos2(rect.center().x - 160.0, rect.top() + 96.0),
            vec2(320.0, 40.0),
        ),
        Align2::CENTER_TOP,
        &body_spec,
        body,
        2,
    );
}
