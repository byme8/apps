mod common;

use common::app_theme;
use gpui::TestAppContext;
use ui_kit_gpui::theme::{self, Appearance, ModeKind, Theme};

#[gpui::test]
fn dark_only_theme_stays_dark_when_light_is_chosen(cx: &mut TestAppContext) {
    // TEST_POINT: an app that ships only a dark palette must keep drawing it when the suite
    // setting says light, instead of falling back to some other palette or reporting Light.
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
    cx.update(|cx| {
        theme::install(
            cx,
            Theme::dark_only(app_theme::PALETTE, app_theme::BODY_PREFERENCE),
        );
        theme::set_appearance(Appearance::Light, cx);
    });
    assert_eq!(
        theme::appearance(),
        Appearance::Light,
        "the choice is still recorded"
    );
    assert_eq!(theme::mode(), ModeKind::Dark, "mode of a dark-only theme");
    assert_eq!(
        *theme::palette(),
        app_theme::PALETTE,
        "palette of a dark-only theme"
    );
}
