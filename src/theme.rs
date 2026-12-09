//! Single source of truth for the design system: colour tokens, type scale,
//! spacing, radii and strokes. Nothing outside this module may hardcode a hex
//! value or a type size.
//!
//! The full token set from `00 · Design System` is defined here, including
//! values no screen uses yet, so the palette and scale never drift from the file.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::Arc;

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
};

// ---------------------------------------------------------------------------
// Colour tokens (Page "00 · Design System", collection "Theme")
// ---------------------------------------------------------------------------

pub const BACKGROUND: Color32 = Color32::from_rgb(0x31, 0x33, 0x38);
pub const SURFACE: Color32 = Color32::from_rgb(0x2B, 0x2D, 0x31);
pub const SURFACE_RAISED: Color32 = Color32::from_rgb(0x38, 0x3A, 0x40);
pub const SURFACE_SUNKEN: Color32 = Color32::from_rgb(0x1E, 0x1F, 0x22);
pub const INPUT: Color32 = Color32::from_rgb(0x38, 0x3A, 0x40);
pub const HOVER: Color32 = Color32::from_rgb(0x35, 0x37, 0x3C);
pub const SELECTED: Color32 = Color32::from_rgb(0x40, 0x42, 0x49);
pub const BORDER: Color32 = Color32::from_rgb(0x3F, 0x41, 0x47);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x1F, 0x20, 0x23);
pub const TEXT: Color32 = Color32::from_rgb(0xDB, 0xDE, 0xE1);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x94, 0x9B, 0xA4);
/// `Text subtle` is `#A0A6AF` in the design file. The handoff note's `#80848E`
/// dates from the older Discord palette and fails WCAG AA (3.38:1) on both
/// Background and Surface; `#A0A6AF` measures 5.16:1 / 5.63:1.
pub const TEXT_SUBTLE: Color32 = Color32::from_rgb(0xA0, 0xA6, 0xAF);
pub const PRIMARY: Color32 = Color32::from_rgb(0x58, 0x65, 0xF2);
pub const PRIMARY_HOVER: Color32 = Color32::from_rgb(0x47, 0x52, 0xC4);
pub const ON_PRIMARY: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const FOCUS: Color32 = PRIMARY;
pub const ACCENT: Color32 = Color32::from_rgb(0xEB, 0x45, 0x9E);
pub const SUCCESS: Color32 = Color32::from_rgb(0x23, 0xA5, 0x5A);
pub const WARNING: Color32 = Color32::from_rgb(0xF0, 0xB2, 0x32);
pub const DANGER: Color32 = Color32::from_rgb(0xDA, 0x37, 0x3C);
pub const INFO: Color32 = Color32::from_rgb(0x00, 0xA8, 0xFC);
/// AA-safe green for small text on Surface.
pub const SUCCESS_TEXT: Color32 = Color32::from_rgb(0x57, 0xC5, 0x7E);
/// AA-safe red for small text on Surface.
pub const DANGER_TEXT: Color32 = Color32::from_rgb(0xF2, 0x7A, 0x7E);

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

pub const APP_W: f32 = 1000.0;
pub const APP_H: f32 = 680.0;
pub const RAIL_W: f32 = 220.0;
/// Horizontal content inset (content padding 20/28).
pub const CONTENT_PAD_X: f32 = 28.0;
pub const CONTENT_PAD_Y: f32 = 20.0;
pub const ROW_H: f32 = 38.0;
pub const CHECKBOX: f32 = 18.0;
pub const TAB_H: f32 = 36.0;
pub const TAB_W: f32 = 204.0;
pub const FIELD_H: f32 = 36.0;
pub const STAT_CARD_W: f32 = 172.0;
pub const STAT_CARD_H: f32 = 100.0;
pub const CHART_CARD_H: f32 = 188.0;
pub const ICON: f32 = 16.0;
pub const ICON_STROKE: f32 = 1.5;
pub const HAIRLINE: f32 = 1.0;
pub const FOCUS_STROKE: f32 = 2.0;
/// Minimum interactive target edge, where the design leaves room for it.
pub const MIN_TARGET: f32 = 44.0;

pub mod space {
    pub const S4: f32 = 4.0;
    pub const S8: f32 = 8.0;
    pub const S12: f32 = 12.0;
    pub const S16: f32 = 16.0;
    pub const S20: f32 = 20.0;
    pub const S24: f32 = 24.0;
    pub const S32: f32 = 32.0;
    pub const S40: f32 = 40.0;
    pub const S48: f32 = 48.0;
    pub const S64: f32 = 64.0;
}

pub mod radius {
    pub const SM: u8 = 4;
    pub const MD: u8 = 8;
    pub const LG: u8 = 12;
}

// ---------------------------------------------------------------------------
// Type scale
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size: f32,
    pub line: f32,
}

pub const DISPLAY: TypeStyle = TypeStyle {
    size: 35.0,
    line: 42.0,
};
pub const H1: TypeStyle = TypeStyle {
    size: 29.0,
    line: 34.0,
};
pub const H2: TypeStyle = TypeStyle {
    size: 24.0,
    line: 28.0,
};
pub const H3: TypeStyle = TypeStyle {
    size: 20.0,
    line: 24.0,
};
pub const BODY_LARGE: TypeStyle = TypeStyle {
    size: 17.0,
    line: 26.0,
};
pub const BODY: TypeStyle = TypeStyle {
    size: 14.0,
    line: 22.0,
};
pub const BODY_SMALL: TypeStyle = TypeStyle {
    size: 12.0,
    line: 18.0,
};
pub const LABEL: TypeStyle = TypeStyle {
    size: 13.0,
    line: 20.0,
};
pub const SUB: TypeStyle = TypeStyle {
    size: 13.0,
    line: 20.0,
};
pub const FIELD: TypeStyle = TypeStyle {
    size: 14.0,
    line: 20.0,
};
pub const TITLE_SMALL: TypeStyle = TypeStyle {
    size: 14.0,
    line: 20.0,
};
pub const CAPTION: TypeStyle = TypeStyle {
    size: 10.0,
    line: 16.0,
};
pub const CODE: TypeStyle = TypeStyle {
    size: 12.0,
    line: 18.0,
};
pub const META: TypeStyle = TypeStyle {
    size: 12.0,
    line: 22.0,
};
pub const SUMMARY: TypeStyle = TypeStyle {
    size: 12.0,
    line: 16.0,
};

pub const FAMILY_UI: &str = "Inter";
pub const FAMILY_UI_SEMIBOLD: &str = "Inter SemiBold";
pub const FAMILY_MONO: &str = "JetBrains Mono";

pub fn regular(style: TypeStyle) -> FontId {
    FontId::new(style.size, FontFamily::Name(FAMILY_UI.into()))
}

pub fn semibold(style: TypeStyle) -> FontId {
    FontId::new(style.size, FontFamily::Name(FAMILY_UI_SEMIBOLD.into()))
}

pub fn mono(style: TypeStyle) -> FontId {
    FontId::new(style.size, FontFamily::Name(FAMILY_MONO.into()))
}

pub fn hairline(color: Color32) -> Stroke {
    Stroke::new(HAIRLINE, color)
}

// ---------------------------------------------------------------------------
// Installation
// ---------------------------------------------------------------------------

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    fonts.font_data.insert(
        FAMILY_UI.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        FAMILY_UI_SEMIBOLD.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-SemiBold.ttf"
        ))),
    );
    fonts.font_data.insert(
        FAMILY_MONO.to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/JetBrainsMono-Regular.ttf"
        ))),
    );

    let default_chain = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let fallbacks = |first: &str| -> Vec<String> {
        let mut chain = vec![first.to_owned()];
        for name in &default_chain {
            if name.as_str() != first {
                chain.push(name.clone());
            }
        }
        chain
    };

    fonts
        .families
        .insert(FontFamily::Name(FAMILY_UI.into()), fallbacks(FAMILY_UI));
    fonts.families.insert(
        FontFamily::Name(FAMILY_UI_SEMIBOLD.into()),
        fallbacks(FAMILY_UI_SEMIBOLD),
    );
    fonts
        .families
        .insert(FontFamily::Name(FAMILY_MONO.into()), fallbacks(FAMILY_MONO));
    ctx.set_fonts(fonts);

    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.animation_time = 0.0;
        style.spacing.item_spacing = egui::vec2(0.0, 0.0);
        style.spacing.button_padding = egui::vec2(0.0, 0.0);
        style.spacing.scroll = egui::style::ScrollStyle {
            floating: false,
            bar_width: 6.0,
            bar_inner_margin: 0.0,
            bar_outer_margin: 0.0,
            ..Default::default()
        };
        style.text_styles = BTreeMap::from([
            (TextStyle::Small, regular(BODY_SMALL)),
            (TextStyle::Body, regular(BODY)),
            (TextStyle::Button, semibold(LABEL)),
            (TextStyle::Heading, regular(H2)),
            (TextStyle::Monospace, mono(CODE)),
        ]);
    });
    ctx.set_visuals_of(egui::Theme::Dark, visuals());
}

fn visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();

    visuals.override_text_color = Some(TEXT);
    visuals.window_fill = BACKGROUND;
    visuals.panel_fill = BACKGROUND;
    visuals.extreme_bg_color = INPUT;
    visuals.faint_bg_color = SURFACE;
    visuals.window_stroke = hairline(BORDER);
    visuals.window_corner_radius = CornerRadius::same(radius::LG);
    visuals.menu_corner_radius = CornerRadius::same(radius::MD);
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = egui::epaint::Shadow::NONE;
    visuals.selection.bg_fill = SELECTED;
    visuals.selection.stroke = hairline(TEXT);
    visuals.hyperlink_color = PRIMARY;
    visuals.text_cursor.stroke = Stroke::new(HAIRLINE, TEXT);

    let flat = egui::style::WidgetVisuals {
        bg_fill: Color32::TRANSPARENT,
        weak_bg_fill: Color32::TRANSPARENT,
        bg_stroke: Stroke::NONE,
        corner_radius: CornerRadius::same(radius::MD),
        fg_stroke: hairline(TEXT),
        expansion: 0.0,
    };
    visuals.widgets.noninteractive = egui::style::WidgetVisuals {
        fg_stroke: hairline(TEXT_MUTED),
        ..flat
    };
    visuals.widgets.inactive = flat;
    visuals.widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: HOVER,
        weak_bg_fill: HOVER,
        ..flat
    };
    visuals.widgets.active = egui::style::WidgetVisuals {
        bg_fill: SELECTED,
        weak_bg_fill: SELECTED,
        ..flat
    };
    visuals.widgets.open = flat;
    visuals
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let channel = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (lighter, darker) = {
            let (la, lb) = (luminance(a), luminance(b));
            if la > lb { (la, lb) } else { (lb, la) }
        };
        (lighter + 0.05) / (darker + 0.05)
    }

    #[test]
    fn text_tokens_meet_wcag_aa() {
        // Every foreground/background pair the app actually paints. `Text muted`
        // is only used on Background and Surface; on Input it would be 4.05:1,
        // so fields use `Text subtle` for hint text instead.
        let pairs = [
            ("text on background", TEXT, BACKGROUND),
            ("text on surface", TEXT, SURFACE),
            ("text on selected", TEXT, SELECTED),
            ("muted on background", TEXT_MUTED, BACKGROUND),
            ("muted on surface", TEXT_MUTED, SURFACE),
            ("subtle on background", TEXT_SUBTLE, BACKGROUND),
            ("subtle on surface", TEXT_SUBTLE, SURFACE),
            ("subtle on hover", TEXT_SUBTLE, HOVER),
            ("subtle on input", TEXT_SUBTLE, INPUT),
        ];
        for (name, foreground, background) in pairs {
            let ratio = contrast(foreground, background);
            assert!(ratio >= 4.5, "{name} is {ratio:.2}:1");
        }
    }

    #[test]
    fn status_text_tokens_meet_wcag_aa_on_surface() {
        for foreground in [SUCCESS_TEXT, DANGER_TEXT, TEXT_SUBTLE] {
            let ratio = contrast(foreground, SURFACE);
            assert!(ratio >= 4.5, "{foreground:?} on SURFACE is {ratio:.2}:1");
        }
    }

    #[test]
    fn primary_button_label_meets_wcag_aa() {
        let ratio = contrast(ON_PRIMARY, PRIMARY);
        assert!(ratio >= 4.5, "on-primary label is {ratio:.2}:1");
        let hover = contrast(ON_PRIMARY, PRIMARY_HOVER);
        assert!(hover >= 4.5, "on-primary label on hover is {hover:.2}:1");
    }
}
