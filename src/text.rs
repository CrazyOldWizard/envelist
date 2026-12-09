//! Small helpers around egui's text layout so every label can be positioned by
//! its design rect and carry the design's explicit line height.

use std::sync::Arc;

use egui::{
    Align2, Color32, FontId, Galley, Painter, Pos2, Rect, Stroke,
    epaint::text::{LayoutJob, TextFormat, TextWrapping},
};

#[derive(Clone)]
pub struct Spec {
    pub font: FontId,
    pub color: Color32,
    pub line: f32,
    pub strike: bool,
}

impl Spec {
    pub fn new(font: FontId, line: f32, color: Color32) -> Self {
        Self {
            font,
            color,
            line,
            strike: false,
        }
    }

    pub fn strike(mut self) -> Self {
        self.strike = true;
        self
    }
}

pub fn layout(
    painter: &Painter,
    spec: &Spec,
    text: &str,
    max_width: f32,
    max_rows: usize,
) -> Arc<Galley> {
    let mut format = TextFormat {
        font_id: spec.font.clone(),
        color: spec.color,
        line_height: Some(spec.line),
        ..Default::default()
    };
    if spec.strike {
        format.strikethrough = Stroke::new(1.0, spec.color);
    }
    let mut job = LayoutJob::default();
    job.append(text, 0.0, format);
    job.wrap = TextWrapping {
        max_width,
        max_rows,
        break_anywhere: max_rows == 1,
        overflow_character: Some('…'),
    };
    painter.layout_job(job)
}

/// Paints single-line (or elided) text anchored inside `rect`.
pub fn draw(painter: &Painter, rect: Rect, align: Align2, spec: &Spec, text: &str) {
    let galley = layout(painter, spec, text, rect.width().max(0.0), 1);
    place(painter, anchor(rect, align), align, galley, spec.color);
}

/// Paints wrapping text anchored at the top of `rect`, limited to `max_rows`.
pub fn draw_wrapped(
    painter: &Painter,
    rect: Rect,
    align: Align2,
    spec: &Spec,
    text: &str,
    max_rows: usize,
) {
    let galley = layout(painter, spec, text, rect.width().max(0.0), max_rows);
    place(painter, anchor(rect, align), align, galley, spec.color);
}

/// Paints a galley anchored at a point.
pub fn place(painter: &Painter, at: Pos2, align: Align2, galley: Arc<Galley>, color: Color32) {
    let rect = align.anchor_size(at, galley.size());
    painter.galley(rect.min, galley, color);
}

fn anchor(rect: Rect, align: Align2) -> Pos2 {
    let x = if align.x() == egui::Align::Min {
        rect.left()
    } else if align.x() == egui::Align::Center {
        rect.center().x
    } else {
        rect.right()
    };
    let y = if align.y() == egui::Align::Min {
        rect.top()
    } else if align.y() == egui::Align::Center {
        rect.center().y
    } else {
        rect.bottom()
    };
    Pos2::new(x, y)
}

pub fn width(painter: &Painter, spec: &Spec, text: &str) -> f32 {
    painter
        .layout_no_wrap(text.to_owned(), spec.font.clone(), spec.color)
        .size()
        .x
}
