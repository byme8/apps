mod common;

use common::app_theme;
use ui_kit_gpui::theme::{self, Palette, SeriesColors};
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
