mod common;

use common::app_theme;
use gpui::{TestAppContext, WindowAppearance};
use ui_kit_gpui::theme::{self, Appearance, Fills, ModeKind, SeriesColors};

fn assert_active(kind: ModeKind) {
    let (canvas, fills, series) = match kind {
        ModeKind::Dark => (app_theme::PALETTE.canvas, Fills::DARK, SeriesColors::DARK),
        ModeKind::Light => (
            app_theme::LIGHT_PALETTE.canvas,
            Fills::LIGHT,
            SeriesColors::LIGHT,
        ),
    };
    assert_eq!(theme::mode(), kind, "mode");
    assert_eq!(theme::palette().canvas, canvas, "{kind:?} canvas");
    assert_eq!(*theme::fills(), fills, "{kind:?} fills");
    assert_eq!(*theme::series(), series, "{kind:?} series");
}

#[gpui::test]
fn runtime_switch_swaps_palette_fills_and_series(cx: &mut TestAppContext) {
    // TEST_POINT: the mode is process-global; every switch must move palette, fills and series
    // together, start dark before any choice, and System must follow the platform's appearance.
    // One test per binary, because the switch is shared by every test in the process.
    assert_eq!(
        theme::appearance(),
        Appearance::Dark,
        "appearance before any set_appearance"
    );
    assert_eq!(
        theme::mode(),
        ModeKind::Dark,
        "mode before any set_appearance"
    );
    cx.update(|cx| theme::install(cx, app_theme::theme()));
    assert_active(ModeKind::Dark);

    cx.update(|cx| theme::set_appearance(Appearance::Light, cx));
    assert_eq!(theme::appearance(), Appearance::Light);
    assert_active(ModeKind::Light);

    cx.update(|cx| theme::set_appearance(Appearance::Dark, cx));
    assert_eq!(theme::appearance(), Appearance::Dark);
    assert_active(ModeKind::Dark);

    let system = cx.update(|cx| cx.window_appearance());
    let expected = match system {
        WindowAppearance::Light | WindowAppearance::VibrantLight => ModeKind::Light,
        WindowAppearance::Dark | WindowAppearance::VibrantDark => ModeKind::Dark,
    };
    cx.update(|cx| theme::set_appearance(Appearance::System, cx));
    assert_eq!(theme::appearance(), Appearance::System);
    assert_active(expected);
}
