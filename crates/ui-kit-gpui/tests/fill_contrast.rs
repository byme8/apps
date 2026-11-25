mod common;

use common::app_theme;
use gpui::Rgba;
use ui_kit_gpui::theme::{self, Fills, Palette, SeriesColors};
use ui_kit_gpui::widgets;

#[test]
fn text_on_fills_and_pressed_fills_meets_aa_in_both_modes() {
    // TEST_POINT: primary and danger buttons put on_fill text on accent or danger, and the pressed
    // state darkens the fill; both must stay readable (WCAG 4.5:1) in the dark and light palettes.
    let palettes: [(&str, Palette); 2] = [("dark", app_theme::PALETTE), ("light", app_theme::LIGHT_PALETTE)];
    for (mode, p) in palettes {
        for (name, fill) in [("accent", p.accent), ("danger", p.danger)] {
            let rest = theme::contrast(p.on_fill, fill);
            assert!(rest >= 4.5, "{mode} on_fill on {name}: {rest:.2}, needs >= 4.5");
            let pressed = widgets::pressed_fill(fill, p.on_fill);
            let ratio = theme::contrast(p.on_fill, pressed);
            assert!(ratio >= 4.5, "{mode} on_fill on pressed {name}: {ratio:.2}, needs >= 4.5");
        }
    }
}

#[test]
fn share_bar_accent_line_and_row_text_stay_readable_in_both_modes() {
    // TEST_POINT: the share bar is a solid neutral fill with an accent (or danger) line along its
    // bottom that carries the reading, so the line needs 3:1 (WCAG 1.4.11) against the bar above it
    // and the row surface below it, and row text needs 4.5:1 on the bar it sits over.
    let modes: [(&str, Palette, Fills); 2] = [
        ("dark", app_theme::PALETTE, Fills::DARK),
        ("light", app_theme::LIGHT_PALETTE, Fills::LIGHT),
    ];
    for (mode, p, f) in modes {
        let rest = theme::lerp(p.canvas, p.line_strong, f.column_bar_rest);
        let focused = theme::lerp(p.canvas, p.line_strong, f.column_bar_focused);
        let marked = theme::lerp(p.canvas, p.danger, f.column_bar_marked);
        let select = theme::lerp(p.canvas, Rgba { a: 1.0, ..p.select }, p.select.a);
        let graphics = [
            ("accent line on resting bar", p.accent, rest),
            ("accent line on focused bar", p.accent, focused),
            ("accent line on canvas", p.accent, p.canvas),
            ("accent line on panel", p.accent, p.panel),
            ("accent line on raised", p.accent, p.raised),
            ("accent line on select", p.accent, select),
            ("danger line on marked bar", p.danger, marked),
            ("danger line on select", p.danger, select),
        ];
        for (name, fg, bg) in graphics {
            let ratio = theme::contrast(fg, bg);
            assert!(ratio >= 3.0, "{mode} {name}: {ratio:.2}, needs >= 3.0");
        }
        let texts = [
            ("text on resting bar", p.text, rest),
            ("text_strong on focused bar", p.text_strong, focused),
            ("danger_text on marked bar", p.danger_text, marked),
        ];
        for (name, fg, bg) in texts {
            let ratio = theme::contrast(fg, bg);
            assert!(ratio >= 4.5, "{mode} {name}: {ratio:.2}, needs >= 4.5");
        }
    }
}

#[test]
fn light_series_colours_meet_non_text_contrast_on_light_surfaces() {
    // TEST_POINT: chart series are graphical objects, so in light mode each one needs 3:1
    // (WCAG 1.4.11) against the canvas and panel it is drawn on.
    let p = app_theme::LIGHT_PALETTE;
    let series = SeriesColors::LIGHT;
    for (i, color) in series.colors.iter().chain([&series.other]).enumerate() {
        for (surface, bg) in [("canvas", p.canvas), ("panel", p.panel)] {
            let ratio = theme::contrast(*color, bg);
            assert!(ratio >= 3.0, "light series {i} on {surface}: {ratio:.2}, needs >= 3.0");
        }
    }
}
